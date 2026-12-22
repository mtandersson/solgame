use crate::board::{BoardLayout, Zone};
pub use crate::freecell_game::FreecellGame as Game;
use crate::freecell_motion::{Frame, Supermove};
use crate::history::{AttemptId, Win};
use crate::resume::{Action as SavedAction, Checkpoint, HistoryProfile, Profile, Timeline};
use solgame_core::freecell::{Move, Pile, Profile as RulesProfile};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot(pub Zone, pub usize);

const AUTO_INTERVAL: f64 = 0.22;

impl FreeTable {
    /// What a screen reader or the status bar says now: the last move while
    /// it is fresh, then where focus is (and what is held).
    pub fn announcement(&self) -> String {
        let rules = self.game.rules();
        let at = |spot: Spot| {
            let index = matches!(spot.0, Zone::Column(_)).then_some(spot.1);
            crate::announcer::at(rules, spot.0, index)
        };
        self.voice
            .say(rules, at(self.focus), self.selected.and_then(at))
    }
}

pub struct FreeTable {
    pub game: Game,
    timeline: Timeline,
    autoplay_due: Option<f64>,
    autoplay_enabled: bool,
    autoplay_new_deal: bool,
    pub focus: Spot,
    pub selected: Option<Spot>,
    pub message: &'static str,
    voice: crate::announcer::Voice,
    supermove: Option<Supermove>,
    supermove_speed: f32,
}

fn pile(zone: Zone) -> Option<Pile> {
    match zone {
        Zone::Cell(i) => Some(Pile::Cell(i)),
        Zone::Column(i) => Some(Pile::Column(i)),
        Zone::Foundation(suit) => Some(Pile::Foundation(suit)),
        Zone::Stock
        | Zone::Waste
        | Zone::WastePile(_)
        | Zone::Discard
        | Zone::Reserve
        | Zone::FoundationPile(_) => None,
    }
}

impl FreeTable {
    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, RulesProfile::Classic)
    }

    pub fn replace_deal(&mut self, seed: u64) {
        let auto = self.autoplay_enabled();
        *self = Self::with_profile(seed, self.game.profile());
        self.inherit_autoplay(auto, true);
    }
    pub fn with_profile(seed: u64, profile: RulesProfile) -> Self {
        let game = Game::with_profile(seed, profile);
        let focus = Spot(Zone::Column(0), game.columns()[0].len().saturating_sub(1));
        Self {
            game,
            timeline: Timeline::new(Self::history_profile(profile), seed),
            autoplay_due: None,
            autoplay_enabled: false,
            autoplay_new_deal: false,
            focus,
            selected: None,
            message: "Ready to play.",
            voice: Default::default(),
            supermove: None,
            supermove_speed: 0.,
        }
    }

    fn history_profile(profile: RulesProfile) -> HistoryProfile {
        match profile {
            RulesProfile::Classic => HistoryProfile::FreeCell,
            RulesProfile::Bakers => HistoryProfile::Bakers,
            RulesProfile::EightOff => HistoryProfile::EightOff,
            RulesProfile::Seahaven => HistoryProfile::Seahaven,
        }
    }

    pub fn progress(&self) -> crate::history::Win {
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

    pub fn from_checkpoint(
        checkpoint: Checkpoint,
        legacy: solgame_core::freecell::Game,
    ) -> io::Result<Self> {
        // The legacy replay validated the file; rebuild the position on the shared engine.
        let mut game = Game::with_profile(legacy.seed(), legacy.profile());
        for action in &checkpoint.actions {
            let SavedAction::FreeCell(mv) = *action else {
                return Err(io::Error::other("Illegal resume action"));
            };
            game.apply(mv)
                .map_err(|_| io::Error::other("Illegal resume action"))?;
        }
        let profile = Self::history_profile(game.profile());
        if checkpoint.profile != Profile::from(profile) || checkpoint.seed != game.seed() {
            return Err(io::Error::other(
                "Checkpoint does not match the resumed game",
            ));
        }
        if game.is_won() {
            return Err(io::Error::other("Only unfinished attempts can be resumed"));
        }
        let mut table = Self::with_profile(game.seed(), game.profile());
        table.game = game;
        table.timeline = Timeline::from_checkpoint(profile, checkpoint)?;
        table.message = "Saved deal resumed.";
        table.depth(0);
        Ok(table)
    }

    pub const fn layout(&self) -> BoardLayout {
        match self.game.profile() {
            RulesProfile::Classic | RulesProfile::Bakers => BoardLayout::FREECELL,
            RulesProfile::EightOff => BoardLayout::EIGHT_OFF,
            RulesProfile::Seahaven => BoardLayout::SEAHAVEN,
        }
    }

    pub fn step(&mut self, step: isize) {
        self.stop_autoplay();
        let zones: Vec<_> = self
            .layout()
            .top_zones()
            .iter()
            .copied()
            .chain((0..self.game.columns().len()).map(Zone::Column))
            .collect();
        let at = zones
            .iter()
            .position(|&zone| zone == self.focus.0)
            .unwrap_or(0);
        let zone = zones[(at as isize + step).rem_euclid(zones.len() as isize) as usize];
        let index = if let Zone::Column(col) = zone {
            self.game.columns()[col].len().saturating_sub(1)
        } else {
            0
        };
        self.focus = Spot(zone, index);
    }

    pub fn depth(&mut self, delta: isize) {
        self.stop_autoplay();
        if let Zone::Column(col) = self.focus.0 {
            self.focus.1 = self
                .focus
                .1
                .saturating_add_signed(delta)
                .min(self.game.columns()[col].len().saturating_sub(1));
        }
    }

    pub fn cancel(&mut self) {
        self.supermove = None;
        self.stop_autoplay();
        self.selected = None;
    }
    pub fn undo(&mut self) {
        self.cancel();
        if self.game.undo() {
            self.timeline.undone();
            self.depth(0);
            self.message = "Move undone.";
        }
    }
    pub fn redo(&mut self) {
        self.cancel();
        if self.game.redo() {
            self.timeline.redone();
            self.depth(0);
            self.message = "Move redone.";
        }
    }
    pub fn can_redo(&self) -> bool {
        self.game.can_redo()
    }

    fn count(&self, Spot(zone, index): Spot) -> Option<usize> {
        match zone {
            Zone::Column(col) => self
                .game
                .columns()
                .get(col)?
                .len()
                .checked_sub(index)
                .filter(|&n| n > 0 && (self.game.profile().can_move_runs() || n == 1)),
            Zone::Cell(i) => self.game.cells().get(i)?.map(|_| 1),
            _ => None,
        }
    }

    pub fn activate(&mut self, spot: Spot) {
        self.stop_autoplay();
        self.focus = spot;
        match self.selected {
            Some(source) if source.0 != spot.0 => {
                self.transfer(source, spot);
            }
            Some(source) if source == spot => {
                self.cancel();
            }
            _ => {
                self.selected = self.count(spot).map(|_| spot);
                if self.selected.is_some() {
                    self.message = "Choose a destination.";
                }
            }
        }
    }

    pub fn autoplay(&self) -> bool {
        self.autoplay_due.is_some()
    }

    pub fn autoplay_enabled(&self) -> bool {
        self.autoplay_enabled
    }

    pub fn inherit_autoplay(&mut self, enabled: bool, start: bool) {
        self.autoplay_enabled = enabled;
        self.autoplay_due = None;
        self.autoplay_new_deal = enabled && start && !self.game.is_won();
    }

    /// The hold/release that confirmed the new deal can outlive that board.
    /// Pause a running timer without cancelling the new board's first idle start.
    pub fn pause_autoplay_timer(&mut self) {
        if self.autoplay_due.take().is_some() {
            self.message = "Safe autoplay paused.";
        }
    }

    pub fn stop_autoplay(&mut self) {
        self.autoplay_new_deal = false;
        self.pause_autoplay_timer();
    }

    pub fn toggle_autoplay(&mut self, now: f64) {
        self.inherit_autoplay(!self.autoplay_enabled, false);
        if self.autoplay_enabled {
            if !self.game.is_won() {
                self.selected = None;
                self.autoplay_due = Some(now + AUTO_INTERVAL);
            }
            self.message = "Safe autoplay on.";
        } else {
            self.message = "Safe autoplay off.";
        }
    }

    pub fn tick_autoplay(&mut self, now: f64) {
        if self.supermove.is_some() {
            return;
        }
        if std::mem::take(&mut self.autoplay_new_deal) {
            // Arm only once the real frame loop reports an idle, landed board;
            // the expired timer from the previous deal is never reused.
            self.autoplay_due = Some(now + AUTO_INTERVAL);
            return;
        }
        if !self.autoplay_due.is_some_and(|due| now >= due) {
            return;
        }
        let Some(mv) = self.game.safe_foundation_move() else {
            self.autoplay_due = None;
            self.message = "No safe foundation moves.";
            return;
        };
        if self.apply_foundation(mv) && !self.game.is_won() {
            self.autoplay_due = Some(now + AUTO_INTERVAL);
            self.message = "Safe card moved to foundation.";
        } else {
            self.stop_autoplay();
        }
    }

    pub fn quick_move(&mut self) {
        self.stop_autoplay();
        if !self.quick_move_at(self.selected.unwrap_or(self.focus)) {
            crate::feedback::rejected();
            self.message = "That card cannot move to its foundation.";
        }
    }

    /// Use the explicit exposed card even when a different card is selected.
    pub fn quick_at(&mut self, spot: Spot, foundation: bool, tableau: bool) -> bool {
        (foundation && self.quick_move_at(spot)) || (tableau && self.quick_tableau_at(spot))
    }
    fn quick_tableau_at(&mut self, spot: Spot) -> bool {
        let Some((count, from)) = self.count(spot).zip(pile(spot.0)) else {
            return false;
        };
        (0..self.game.columns().len()).any(|i| {
            self.try_move(Move {
                from,
                to: Pile::Column(i),
                count,
            })
        })
    }
    pub fn quick_move_at(&mut self, spot: Spot) -> bool {
        let mv = (self.count(spot) == Some(1))
            .then(|| pile(spot.0))
            .flatten()
            .and_then(|source| self.game.foundation_move(source));
        if !mv.is_some_and(|mv| self.apply_foundation(mv)) {
            return false;
        }
        self.stop_autoplay();
        self.message = "Card moved to foundation.";
        true
    }

    fn apply_foundation(&mut self, mv: Move) -> bool {
        let Pile::Foundation(suit) = mv.to else {
            return false;
        };
        if !self.apply(mv) {
            return false;
        }
        self.selected = None;
        self.focus = Spot(Zone::Foundation(suit), 0);
        true
    }

    fn apply(&mut self, mv: Move) -> bool {
        if self.game.apply(mv).is_err() {
            return false;
        }
        self.timeline.applied(SavedAction::FreeCell(mv));
        true
    }

    pub fn transfer(&mut self, source: Spot, target: Spot) {
        self.stop_autoplay();
        let mv = self
            .count(source)
            .zip(pile(source.0))
            .zip(pile(target.0))
            .map(|((count, from), to)| Move { from, to, count });
        if !mv.is_some_and(|mv| self.try_move(mv)) {
            crate::feedback::rejected();
            self.message = "That move is not legal.";
        }
    }
    /// The desktop arms motion only when it can animate a settled board.
    pub fn set_supermove_speed(&mut self, scale: f32) {
        self.supermove_speed = scale;
    }

    pub fn supermove_frame(&self) -> Option<Frame<'_>> {
        self.supermove.as_ref()?.frame(self.game.rules())
    }

    pub fn advance_supermove(&mut self, dt: f32, skip: bool) {
        if let Some(motion) = &mut self.supermove {
            if skip || !motion.advance(dt) {
                self.supermove = None;
            }
        }
    }

    /// Typed transfers use the same timeline and focus updates as pointer play.
    pub(crate) fn try_move(&mut self, mv: Move) -> bool {
        let motion = Supermove::plan(&self.game, mv, self.supermove_speed);
        if !self.apply(mv) {
            return false;
        }
        self.supermove = motion.filter(|plan| plan.matches(self.game.rules()));
        self.stop_autoplay();
        let target = Spot(
            match mv.to {
                Pile::Column(i) => Zone::Column(i),
                Pile::Cell(i) => Zone::Cell(i),
                Pile::Foundation(s) => Zone::Foundation(s),
            },
            0,
        );
        self.selected = None;
        self.focus = target;
        if let Zone::Column(col) = target.0 {
            self.focus.1 = self.game.columns()[col].len().saturating_sub(1);
        }
        self.message = "Moved.";
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seeded(seed: u64, prep: &[(usize, usize)]) -> FreeTable {
        let pile = |n: usize| match n {
            0..=7 => Pile::Column(n),
            8..=11 => Pile::Cell(n - 8),
            _ => Pile::Foundation(solgame_core::Suit::ALL[n - 12]),
        };
        let mut table = FreeTable::new(seed);
        for &(from, to) in prep {
            assert!(
                table.try_move(Move {
                    from: pile(from),
                    to: pile(to),
                    count: 1,
                }),
                "seed {seed}: {from} -> {to}"
            );
            assert!(table.supermove_frame().is_none());
        }
        table.set_supermove_speed(1.);
        table
    }

    fn assert_steps(table: &mut FreeTable, expected: &[(Pile, Pile)]) {
        use solgame_core::engine::Action;
        let rules = table.game.rules().clone();
        let checkpoint = table.checkpoint().unwrap().actions;
        for (i, &(from, to)) in expected.iter().enumerate() {
            let frame = table.supermove_frame().expect("visible flight stage");
            assert_eq!(
                table.game.action_for(Move { from, to, count: 1 }),
                Some(Action::Move {
                    from: frame.from,
                    to: frame.to,
                    count: 1,
                })
            );
            assert_eq!(
                frame.before.zone(frame.from).last().unwrap().card,
                frame.card
            );
            assert_eq!(frame.after.zone(frame.to).last().unwrap().card, frame.card);
            assert_eq!(&rules, table.game.rules(), "stage {i}");
            assert_eq!(checkpoint, table.checkpoint().unwrap().actions);
            table.advance_supermove(0.1001, false);
        }
        assert!(table.supermove_frame().is_none());
    }

    #[test]
    fn free_supermove_activation_has_five_stages_but_one_undo_and_save_action() {
        use Pile::{Cell, Column};
        let mut table = seeded(7, &[(3, 2), (0, 2)]);
        let before = table.game.clone();
        let mv = Move {
            from: Column(2),
            to: Column(4),
            count: 3,
        };
        let from = Spot(Zone::Column(2), table.game.columns()[2].len() - mv.count);
        let to = Spot(Zone::Column(4), table.game.columns()[4].len() - 1);
        table.activate(from);
        table.activate(to);
        assert_eq!(before.move_count() + 1, table.game.move_count());
        assert_eq!(
            table.checkpoint().unwrap().actions.last(),
            Some(&SavedAction::FreeCell(mv))
        );
        assert_steps(
            &mut table,
            &[
                (Column(2), Cell(0)),
                (Column(2), Cell(1)),
                (Column(2), Column(4)),
                (Cell(1), Column(4)),
                (Cell(0), Column(4)),
            ],
        );
        table.undo();
        assert_eq!(table.game.columns(), before.columns());
        assert_eq!(table.game.cells(), before.cells());
        assert_eq!(table.game.move_count(), before.move_count());
        assert!(table.supermove_frame().is_none());
        table.redo();
        assert_eq!(table.game.move_count(), before.move_count() + 1);
        assert!(table.supermove_frame().is_none());
    }

    #[test]
    fn free_supermove_transfer_really_uses_the_spare_column_with_no_free_cells() {
        use Pile::Column;
        let mut table = seeded(
            3,
            &[
                (3, 13),
                (4, 14),
                (4, 10),
                (4, 14),
                (3, 14),
                (4, 1),
                (5, 1),
                (5, 9),
                (4, 8),
                (4, 11),
                (6, 2),
            ],
        );
        assert!(table.game.cells().iter().all(Option::is_some));
        assert!(table.game.columns()[4].is_empty());
        table.transfer(
            Spot(Zone::Column(2), table.game.columns()[2].len() - 2),
            Spot(Zone::Column(5), 0),
        );
        assert_steps(
            &mut table,
            &[
                (Column(2), Column(4)),
                (Column(2), Column(5)),
                (Column(4), Column(5)),
            ],
        );
        assert!(table.game.columns()[4].is_empty());
    }

    #[test]
    fn free_supermove_empty_destination_is_not_used_as_scratch_and_skip_keeps_move() {
        use Pile::{Cell, Column};
        let mut table = seeded(
            1,
            &[
                (0, 2),
                (6, 4),
                (1, 9),
                (6, 10),
                (9, 4),
                (6, 11),
                (6, 1),
                (6, 0),
                (6, 9),
            ],
        );
        let mv = Move {
            from: Column(0),
            to: Column(6),
            count: 2,
        };
        assert!(table.try_move(mv));
        let frame = table.supermove_frame().unwrap();
        let action = table
            .game
            .action_for(Move {
                from: Column(0),
                to: Cell(0),
                count: 1,
            })
            .unwrap();
        assert_eq!(
            action,
            solgame_core::engine::Action::Move {
                from: frame.from,
                to: frame.to,
                count: 1
            }
        );
        let after = table.game.clone();
        table.inherit_autoplay(true, true);
        table.tick_autoplay(100.);
        assert!(
            !table.autoplay(),
            "first Auto timer must not arm mid-flight"
        );
        table.advance_supermove(0., true);
        assert!(table.supermove_frame().is_none());
        assert_eq!(table.game, after);
        table.tick_autoplay(101.);
        assert!(table.autoplay());
    }

    #[test]
    fn free_supermove_quick_tableau_respects_the_slow_duration_cap() {
        let mut table = seeded(7, &[(3, 2), (0, 2)]);
        table.set_supermove_speed(2.);
        let from = Spot(Zone::Column(2), table.game.columns()[2].len() - 3);
        assert!(table.quick_at(from, false, true));
        let actions = table.checkpoint().unwrap().actions;
        assert!(matches!(
            actions.last(),
            Some(SavedAction::FreeCell(Move { count: 3, .. }))
        ));
        table.advance_supermove(0.899, false);
        assert!(table.supermove_frame().is_some());
        table.advance_supermove(0.002, false);
        assert!(table.supermove_frame().is_none());
        assert_eq!(table.checkpoint().unwrap().actions, actions);
    }

    #[test]
    fn free_supermove_motion_off_and_illegal_transfer_do_not_animate() {
        use Pile::Column;
        let mut table = seeded(7, &[(3, 2), (0, 2)]);
        let before = table.game.clone();
        assert!(!table.try_move(Move {
            from: Column(2),
            to: Column(2),
            count: 3
        }));
        assert_eq!(table.game, before);
        assert!(table.supermove_frame().is_none());
        table.set_supermove_speed(0.);
        assert!(table.try_move(Move {
            from: Column(2),
            to: Column(4),
            count: 3
        }));
        assert!(table.supermove_frame().is_none());
        assert_eq!(table.game.move_count(), before.move_count() + 1);
    }

    fn two_aces() -> (FreeTable, [Spot; 2]) {
        use solgame_core::Rank;
        (0..256)
            .find_map(|seed| {
                let table = FreeTable::new(seed);
                let aces: Vec<_> = table
                    .game
                    .columns()
                    .iter()
                    .enumerate()
                    .filter_map(|(column, cards)| {
                        (cards.last()?.rank == Rank::Ace)
                            .then_some(Spot(Zone::Column(column), cards.len() - 1))
                    })
                    .collect();
                (aces.len() >= 2).then(|| (table, [aces[0], aces[1]]))
            })
            .expect("fixture with two exposed aces")
    }

    #[test]
    fn autoplay_paces_single_foundation_moves_through_checkpoint_and_undo() -> io::Result<()> {
        let (mut table, [a, _]) = two_aces();
        table.transfer(a, Spot(Zone::Cell(0), 0));
        table.toggle_autoplay(1.);
        assert!(table.autoplay());
        table.tick_autoplay(1.21);
        assert_eq!(table.checkpoint()?.actions.len(), 1);
        let before = table.game.clone();
        let mv = table.game.safe_foundation_move().unwrap();
        assert_eq!(mv.from, Pile::Cell(0));
        table.tick_autoplay(4.0);
        let mut expected = before.clone();
        expected.apply(mv).unwrap();
        assert_eq!(table.game, expected);
        table.tick_autoplay(4.0);
        assert_eq!(table.checkpoint()?.actions.len(), 2);
        let mv = table.game.safe_foundation_move().unwrap();
        assert!(matches!(mv.from, Pile::Column(_)));
        table.tick_autoplay(5.0);
        assert_eq!(table.checkpoint()?.actions.len(), 3);
        let saved = table.checkpoint()?;
        let crate::resume::Resumed::FreeCell(game) = saved.replay()? else {
            panic!("wrong engine");
        };
        let resumed = FreeTable::from_checkpoint(saved, game)?;
        assert_eq!(resumed.game, table.game);
        assert!(!resumed.autoplay());
        table.undo();
        assert_eq!(table.game, expected);
        assert!(!table.autoplay());
        table.tick_autoplay(10.0);
        assert_eq!(table.game, expected);
        Ok(())
    }

    #[test]
    fn quick_move_prefers_selection_rejects_buried_cards_and_interrupts_auto() {
        let (mut table, [first, second]) = two_aces();
        let initial = table.game.clone();
        table.toggle_autoplay(0.);
        table.cancel();
        table.tick_autoplay(99.);
        assert_eq!(table.game, initial);
        assert!(!table.autoplay());

        table.focus = Spot(first.0, first.1 - 1);
        table.quick_move();
        assert_eq!(table.game, initial);
        table.focus = first;
        table.selected = Some(second);
        table.quick_move();
        let mut expected = initial.clone();
        let selected = initial.foundation_move(pile(second.0).unwrap()).unwrap();
        expected.apply(selected).unwrap();
        assert_eq!(table.game, expected);
        assert_eq!(table.selected, None);
        table.toggle_autoplay(100.);
        assert!(!table.autoplay_enabled());
        table.toggle_autoplay(100.);
        assert!(table.autoplay());
        table.focus = first;
        table.quick_move();
        expected
            .apply(initial.foundation_move(pile(first.0).unwrap()).unwrap())
            .unwrap();
        assert_eq!(table.game, expected);
        assert!(!table.autoplay());
    }

    #[test]
    fn autoplay_holds_when_no_safe_move_available_and_does_not_shuffle() {
        let mut table = (0..256)
            .map(FreeTable::new)
            .find(|table| table.game.safe_foundation_move().is_none())
            .unwrap();
        let initial = table.game.clone();
        table.toggle_autoplay(0.);
        table.tick_autoplay(1.);
        assert_eq!(table.game, initial);
        assert!(!table.autoplay());
    }

    #[test]
    fn checkpoint_restores_applied_moves_and_undo() -> io::Result<()> {
        use crate::resume::{Resumed, Store};

        let mut table = FreeTable::new(42);
        let origin = table.focus;
        table.transfer(origin, Spot(Zone::Cell(0), 0));
        let other = Spot(Zone::Column(1), table.game.columns()[1].len() - 1);
        table.transfer(other, Spot(Zone::Cell(1), 0));
        table.undo();
        table.transfer(other, Spot(Zone::Cell(0), 0)); // occupied; not added
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::FreeCell);
        assert_eq!(checkpoint.actions.len(), 1);
        let path = std::env::temp_dir().join(format!(
            "solgame-checkpoint-freecell-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let store = Store::new(path.clone());
        store.save(&checkpoint)?;
        let (stored, Resumed::FreeCell(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let mut restored = FreeTable::from_checkpoint(stored, game)?;
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        assert!(restored.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        assert_eq!(restored.game, table.game);
        restored.undo();
        assert_eq!(restored.game, Game::new(42));
        assert!(restored.checkpoint()?.actions.is_empty());
        std::fs::remove_file(path)
    }

    #[test]
    fn click_transfer_and_undo_restore_the_deal() {
        let mut table = FreeTable::new(42);
        let start = table.game.clone();
        let source = table.focus;
        let cell = Spot(Zone::Cell(0), 0);
        table.activate(source);
        table.activate(cell);
        assert!(table.game.cells()[0].is_some());
        assert_eq!(table.focus, cell);
        table.undo();
        assert_eq!(table.game, start);
    }

    #[test]
    fn focus_navigates_cells_columns_and_a_sequence() {
        let mut table = FreeTable::new(42);
        table.depth(-1);
        assert_eq!(table.focus, Spot(Zone::Column(0), 5));
        table.step(-1);
        assert!(matches!(table.focus.0, Zone::Foundation(_)));
        table.step(1);
        assert_eq!(table.focus, Spot(Zone::Column(0), 6));
    }

    #[test]
    fn freecell_announces_focus_and_moves_with_the_shared_sentences() {
        let mut table = FreeTable::new(5);
        assert_eq!(table.announcement(), "Nine of hearts, column 1, face up");
        table.focus = Spot(Zone::Cell(0), 0);
        assert_eq!(table.announcement(), "Free cell 1, empty");
        table.focus = Spot(Zone::Foundation(solgame_core::Suit::Spades), 0);
        assert_eq!(
            table.announcement(),
            "Spades foundation, empty, takes the ace of spades"
        );
    }
}
