//! Input translation for any shared-engine game with stock, waste, foundations,
//! cells and tableau piles. Legality, dealing and undo belong to the rules
//! engine; this holds focus, selection, pacing and the attempt/save timeline.
//! Pile order for keyboard focus is the spec's zone order.

use crate::announcer::{self, Announcer};
use crate::auto_pacing::AutoPacing;
use crate::clock::{Clock, SystemClock};
use crate::desktop;
use crate::freecell_motion::{Frame, Supermove};
use crate::geometry::Rect;
use crate::history::{Attempt, AttemptId, Deal, History, RecordedScore, Win};
use crate::spec_game::SpecGame;
use crate::table_motion::{self, StockShape, TableMotion};
use solgame_core::engine::registry::{Activation, BoardProfile, Strip};
use solgame_core::engine::{
    assist, klondike, registry,
    save::{SaveGame, MAX_ACTIONS},
    Action, Event, Game as _, GroupSlots, IllegalMove, Layout, MaxRun, PairMatch, RankStep,
    RuleGame, ZoneId, ZoneRole, MAX_GROUP_SLOTS,
};
use solgame_core::scoring::{Mode as ScoringMode, Natural, Score};
use solgame_core::DrawProfile;
use std::collections::VecDeque;
use std::io;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spot {
    pub zone: ZoneId,
    /// Card index within a tableau pile; zero for every other pile.
    pub index: usize,
}

/// A move's sentence, valid while the move count and (once known) the focus are unchanged.
struct LastMove {
    moves: usize,
    focus: Option<Spot>,
    text: String,
}

pub struct GenericTable {
    pub game: RuleGame,
    attempt: Attempt,
    timeline: Vec<Action>,
    /// One score per move count, while this deal is scored.
    scoring: Option<Vec<Score>>,
    /// The player's choice for the next classic deal; this one keeps its own.
    next_scoring: ScoringMode,
    observed_win: bool,
    pub autoplay: bool,
    allow_forced_reveals: bool,
    /// The player, not only Auto, has moved a card in this deal.
    touched: bool,
    auto: AutoPacing,
    announcer: std::cell::RefCell<Announcer>,
    /// The last move's sentence, with the move count and focus it was made at.
    last_move: std::cell::RefCell<Option<LastMove>>,
    /// Bumped on every move, undo and redo so a cached sentence never outlives its board.
    serial: u64,
    command_pending: bool,
    motions: Vec<TableMotion>,
    /// A run being shown card by card, and how fast; zero shows none.
    supermove: Option<Supermove>,
    supermove_speed: f32,
    finish: VecDeque<Action>,
    pub focus: Spot,
    pub selected: Option<Spot>,
    group: Vec<ZoneId>,
    pub message: &'static str,
    variant: SpecGame,
    /// Zones that keyboard focus visits, in order.
    piles: Vec<ZoneId>,
    activation: Activation,
}

fn other(io: &str) -> io::Error {
    io::Error::other(io.to_owned())
}

impl GenericTable {
    /// Share the attempt timeline with the host's animation and input timers.
    pub fn clock(&self) -> Arc<dyn Clock> {
        self.attempt.clock()
    }

    pub fn new(game_id: &str, seed: u64) -> io::Result<Self> {
        Self::new_with_clock(game_id, seed, Arc::new(SystemClock))
    }

    /// Start a catalog deal on the host's monotonic timeline.
    pub fn new_with_clock(game_id: &str, seed: u64, clock: Arc<dyn Clock>) -> io::Result<Self> {
        let entry = registry::lookup_str(game_id).ok_or_else(|| other("Unknown game"))?;
        let game = entry.start(seed).map_err(|e| other(&e.to_string()))?;
        Self::from_game(game, |deal| Attempt::start_with_clock(deal, clock))
    }

    /// A classic Klondike deal scored as the player chose. Vegas has rules of
    /// its own, which the catalog does not list.
    pub fn classic(draw: DrawProfile, seed: u64, mode: ScoringMode) -> io::Result<Self> {
        Self::classic_with_clock(draw, seed, mode, Arc::new(SystemClock))
    }

    /// Start classic Klondike on the supplied clock, including Vegas deals.
    pub fn classic_with_clock(
        draw: DrawProfile,
        seed: u64,
        mode: ScoringMode,
        clock: Arc<dyn Clock>,
    ) -> io::Result<Self> {
        let mut table = if mode == ScoringMode::Vegas {
            let game =
                RuleGame::new(klondike::vegas(draw), seed).map_err(|e| other(&e.to_string()))?;
            Self::from_game(game, |deal| Attempt::start_with_clock(deal, clock))?
        } else {
            let id = match draw {
                DrawProfile::One => klondike::KLONDIKE_DRAW1,
                DrawProfile::Three => klondike::KLONDIKE_DRAW3,
            };
            Self::new_with_clock(id, seed, clock)?
        };
        table.next_scoring = mode;
        table.scoring = Score::start(table.game.spec(), mode).map(|score| vec![score]);
        Ok(table)
    }

    /// The draw of a classic Klondike deal, scored or not; `None` elsewhere.
    pub fn klondike_draw(&self) -> Option<DrawProfile> {
        match self.game.spec().id.as_str() {
            klondike::KLONDIKE_DRAW1 | klondike::VEGAS_DRAW1 => Some(DrawProfile::One),
            klondike::KLONDIKE_DRAW3 | klondike::VEGAS_DRAW3 => Some(DrawProfile::Three),
            _ => None,
        }
    }

    /// Another deal of this game, not yet started. A classic Klondike deal
    /// takes `draw` and the scoring `mode`; the choice for later deals stays.
    pub fn deal_again(&self, seed: u64, draw: DrawProfile, mode: ScoringMode) -> io::Result<Self> {
        let mut table = if self.klondike_draw().is_some() {
            Self::classic_with_clock(draw, seed, mode, self.attempt.clock())?
        } else {
            Self::new_with_clock(self.game.spec().id.as_str(), seed, self.attempt.clock())?
        };
        table.next_scoring = self.next_scoring;
        Ok(table)
    }

    pub const fn next_scoring(&self) -> ScoringMode {
        self.next_scoring
    }

    /// The current attempt keeps its original scoring mode.
    pub fn set_next_scoring(&mut self, mode: ScoringMode) {
        self.next_scoring = mode;
    }

    pub fn scoring_mode(&self) -> ScoringMode {
        self.score().map_or(ScoringMode::None, Score::mode)
    }

    fn score(&self) -> Option<Score> {
        self.scoring.as_ref()?.get(self.game.move_count()).copied()
    }

    /// The score every game has, such as cards left in Golf or cards brought home.
    fn natural_score(&self) -> RecordedScore {
        let kind = Natural::of(self.game.spec());
        RecordedScore::Natural(kind, kind.points(&self.game))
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

    /// Whether Vegas has run out of passes through the stock.
    pub fn vegas_stock_exhausted(&self) -> bool {
        self.scoring_mode() == ScoringMode::Vegas
            && self
                .game
                .spec()
                .first_of(ZoneRole::Stock)
                .is_some_and(|stock| self.game.zone(stock).is_empty())
            && self.stock_action().is_none()
    }

    fn from_game(game: RuleGame, attempt: impl FnOnce(Deal) -> Attempt) -> io::Result<Self> {
        let variant = SpecGame::from_game_id(game.spec().id.as_str())
            .ok_or_else(|| other("Game has no history identity"))?;
        let spec = game.spec();
        let profile = desktop::profile(spec);
        let piles: Vec<ZoneId> = spec
            .zones
            .iter()
            .enumerate()
            .filter(|(_, z)| {
                desktop::accepts(profile.focus, spec, z.role)
                    && (z.role != ZoneRole::Discard
                        || spec.pair.is_some()
                        || spec.jokers > 0
                        || spec.rules.iter().any(|rule| rule.to == ZoneRole::Discard))
            })
            .map(|(i, _)| ZoneId(i as u16))
            .collect();
        let deal = Deal {
            variant,
            seed: game.seed(),
            shuffle_version: spec.shuffle_revision,
        };
        let mut table = Self {
            attempt: attempt(deal),
            timeline: Vec::new(),
            scoring: None,
            next_scoring: ScoringMode::None,
            observed_win: false,
            autoplay: false,
            allow_forced_reveals: false,
            touched: false,
            auto: AutoPacing::default(),
            announcer: Default::default(),
            last_move: Default::default(),
            serial: 0,
            command_pending: false,
            motions: Vec::new(),
            supermove: None,
            supermove_speed: 0.,
            finish: VecDeque::new(),
            focus: Spot {
                zone: piles[0],
                index: 0,
            },
            selected: None,
            group: Vec::new(),
            // A pyramid deal opens by saying what makes a pair.
            message: if matches!(profile.board, BoardProfile::Columns(Strip::CountedRuns(_))) {
                if spec
                    .collect
                    .is_some_and(|run| run.link.rank == RankStep::Ascending)
                {
                    "Move ascending runs. Fill every column before dealing a stock row."
                } else {
                    "Move descending runs. Fill every column before dealing a stock row."
                }
            } else if crate::pyramid_board::layout(spec).is_some()
                && spec
                    .pair
                    .as_ref()
                    .is_some_and(|rule| rule.matching == PairMatch::Sum(13))
            {
                "Match two cards that sum to 13. Remove kings alone."
            } else {
                "Ready to play."
            },
            variant,
            piles,
            activation: desktop::activation(profile.activation, spec),
            game,
        };
        table.focus = table.at(0);
        // A game played out of its columns starts there, not on an empty cell.
        let no_stock = table.game.spec().first_of(ZoneRole::Stock).is_none();
        if (profile.safe_home && no_stock) || !table.is_available(table.focus) {
            let first = table.game.spec().first_of(ZoneRole::Tableau);
            if let Some(n) = first.and_then(|z| table.piles.iter().position(|&p| p == z)) {
                table.focus = table.at(n);
            }
            // Without columns, the first pile that can be used.
            table.settle_focus();
        }
        table.follow_clock();
        Ok(table)
    }

    pub fn variant(&self) -> SpecGame {
        self.variant
    }

    fn role(&self, zone: ZoneId) -> ZoneRole {
        self.game.spec().zones[zone.index()].role
    }

    pub fn ordinal(&self, spot: Spot) -> usize {
        self.piles.iter().position(|&z| z == spot.zone).unwrap_or(0)
    }

    /// The spot for pile `n`; stacked sources focus their playable top card.
    fn cell_has_depth(&self, zone: ZoneId) -> bool {
        self.game
            .spec()
            .zones
            .get(zone.index())
            .is_some_and(|spec| {
                spec.role == ZoneRole::Cell
                    && matches!(spec.layout, Layout::FanDown | Layout::FanRight)
            })
    }

    /// A foundation whose cards all show, as the next one depends on them.
    fn home_has_depth(&self, zone: ZoneId) -> bool {
        self.role(zone) == ZoneRole::Foundation && self.is_fanned(zone)
    }

    /// The stock of a game where its open top card can be paired.
    fn pairs_from_stock(&self, zone: ZoneId) -> bool {
        let pair = self.game.spec().pair.as_ref();
        self.role(zone) == ZoneRole::Stock
            && pair.is_some_and(|rule| rule.from.contains(&ZoneRole::Stock))
    }

    pub fn at(&self, n: usize) -> Spot {
        let zone = self.piles[n % self.piles.len()];
        let index = if matches!(
            self.role(zone),
            ZoneRole::Tableau | ZoneRole::Waste | ZoneRole::Reserve
        ) || self.cell_has_depth(zone)
            || self.home_has_depth(zone)
            || self.pairs_from_stock(zone)
        {
            self.game.zone(zone).len().saturating_sub(1)
        } else {
            0
        };
        Spot { zone, index }
    }

    pub fn same_pile(a: Spot, b: Spot) -> bool {
        a.zone == b.zone
    }

    /// Whether keyboard focus may stop here. Empty piles stay selectable so that
    /// focus order never depends on the position, except in games played by
    /// pairing cards: there only a card that can take part (or the stock, while
    /// it holds cards) is a stop, as covered Pyramid cards cannot be pressed.
    pub(crate) fn is_available(&self, spot: Spot) -> bool {
        if !self.uses_pair_gestures() {
            return true;
        }
        if self.game.spec().is_memory() {
            return !self.game.zone(spot.zone).is_empty();
        }
        match self.role(spot.zone) {
            // An empty stock can still close gaps (Monte Carlo).
            ZoneRole::Stock => {
                !self.game.zone(spot.zone).is_empty() || self.stock_action().is_some()
            }
            ZoneRole::Discard => true,
            _ => {
                let top = self.game.zone(spot.zone).len().saturating_sub(1);
                let takes_a_card = || self.game.vacancy(spot.zone).is_some();
                self.pair_card(Spot {
                    zone: spot.zone,
                    index: top,
                }) || self.game.zone(spot.zone).is_empty() && takes_a_card()
            }
        }
    }

    /// Focus `spot`'s pile after the board changed, moving on if that pile is
    /// no longer a stop.
    fn refocus(&mut self, spot: Spot) {
        self.focus = self.at(self.ordinal(spot));
        self.settle_focus();
        self.follow_clock();
    }

    /// Clock has one playable card at a time, so focus goes to it by itself.
    fn follow_clock(&mut self) {
        if let Some(zone) = self.game.clock_active() {
            self.focus = self.at(self.ordinal(Spot { zone, index: 0 }));
        }
    }

    fn settle_focus(&mut self) {
        if !self.is_available(self.focus) {
            self.change_pile(1);
        }
    }

    /// A column whose buried cards can be read one by one.
    fn is_fanned(&self, zone: ZoneId) -> bool {
        self.game
            .spec()
            .zones
            .get(zone.index())
            .is_some_and(|spec| matches!(spec.layout, Layout::FanDown | Layout::FanRight))
    }

    fn stock_action(&self) -> Option<Action> {
        [Action::Draw, Action::DealRow, Action::Fill, Action::Redeal]
            .into_iter()
            .find(|&a| self.game.can_apply(a))
    }

    /// Whether this game has a stock pile at all.
    pub fn has_stock(&self) -> bool {
        self.game.spec().first_of(ZoneRole::Stock).is_some()
    }

    /// Whether several cards can leave a reserve together.
    fn reserve_gives_runs(&self) -> bool {
        let mut rules = self.game.spec().rules.iter();
        rules.any(|rule| rule.from == ZoneRole::Reserve && rule.max_run == MaxRun::Unlimited)
    }

    /// The zone and number of cards a press on `spot` would pick up.
    fn source(&self, spot: Spot) -> Option<(ZoneId, usize)> {
        let len = self.game.zone(spot.zone).len();
        let count = match self.role(spot.zone) {
            // Stacked rendering does not imply a whole-pile transfer. Only a
            // typed whole-pile route (as in Accordion) changes the gesture.
            ZoneRole::Tableau
                if self.game.spec().zones[spot.zone.index()].layout == Layout::Pile
                    && self.game.spec().rules.iter().any(|rule| {
                        rule.from == ZoneRole::Tableau && rule.max_run == MaxRun::WholePile
                    }) =>
            {
                len
            }
            ZoneRole::Tableau => len.checked_sub(spot.index).filter(|&c| c > 0)?,
            // Any card of the pocket picks up everything in it.
            ZoneRole::Cell
                if self.game.spec().zones[spot.zone.index()]
                    .opens_after
                    .is_some()
                    && self.game.spec().zones[spot.zone.index()].capacity.is_none() =>
            {
                len
            }
            ZoneRole::Cell if self.cell_has_depth(spot.zone) => {
                len.checked_sub(spot.index).filter(|&c| c > 0)?
            }
            ZoneRole::Stock => return None,
            ZoneRole::Foundation
                if self.home_has_depth(spot.zone) && len.checked_sub(1) != Some(spot.index) =>
            {
                return None
            }
            ZoneRole::Reserve if self.reserve_gives_runs() => {
                len.checked_sub(spot.index).filter(|&c| c > 0)?
            }
            ZoneRole::Reserve if len.checked_sub(1) != Some(spot.index) => return None,
            ZoneRole::Waste
                if len.checked_sub(1) != Some(spot.index)
                    && self.game.spec().zones_of(ZoneRole::Waste).len() > 1 =>
            {
                return None
            }
            _ => 1,
        };
        (self.game.can_lift(spot.zone, count)
            || self.game.can_lift_compound(spot.zone, count)
            || (count == 1 && self.makes_pair(spot.zone)))
        .then_some((spot.zone, count))
    }

    /// Whether the top card of this pile can leave together with another one.
    fn makes_pair(&self, zone: ZoneId) -> bool {
        self.game.spec().pair.is_some()
            && (0..self.piles.len()).map(|i| self.at(i).zone).any(|other| {
                let pair = Action::Pair(zone.min(other), zone.max(other));
                self.game.can_apply(pair)
            })
    }

    /// Accept only the top exposed card of a zone participating in this pair rule.
    fn pair_card(&self, spot: Spot) -> bool {
        if self.game.spec().is_memory() {
            return false;
        }
        let Some(rule) = self.game.spec().pair.as_ref() else {
            return false;
        };
        let Some(zone) = self.game.spec().zones.get(spot.zone.index()) else {
            return false;
        };
        let cards = self.game.zone(spot.zone);
        rule.from.contains(&zone.role)
            && !self.game.is_covered(spot.zone)
            && cards.len().checked_sub(1) == Some(spot.index)
            && cards.last().is_some_and(|card| card.face_up)
    }

    /// The pair that these cards make, or the move of the first one to the other pile.
    fn pair_play(&self, from: Spot, to: Spot) -> Option<Action> {
        if Self::same_pile(from, to) || !self.pair_card(from) {
            return None;
        }
        // Match engine enumeration: reversing the input gesture doesn't
        // change discard order or the action written into the replay.
        let (a, b) = if from.zone.index() < to.zone.index() {
            (from.zone, to.zone)
        } else {
            (to.zone, from.zone)
        };
        let pair = self.pair_card(to).then_some(Action::Pair(a, b));
        let step = Action::Move {
            from: from.zone,
            count: 1,
            to: to.zone,
        };
        let mut plays = pair.into_iter().chain([step]);
        plays.find(|&play| self.game.can_apply(play))
    }

    fn play_pair(&mut self, from: Spot, to: Spot) -> bool {
        let Some(play) = self.pair_play(from, to) else {
            return false;
        };
        if !self.apply(play) {
            return false;
        }
        self.selected = None;
        self.refocus(to);
        self.message = match play {
            Action::Pair(..) => "Pair removed.",
            _ => "Card moved.",
        };
        true
    }

    fn turn_up(&mut self, spot: Spot) {
        if self.role(spot.zone) == ZoneRole::Discard || self.game.zone(spot.zone).is_empty() {
            return;
        }
        self.focus = spot;
        if !self.apply(Action::TurnUp(spot.zone)) {
            crate::feedback::rejected();
            self.last_move.take();
            self.message = "That card is already open. Turn up another one.";
            return;
        }
        self.message = match self.game.turned_up().len() {
            0 => "A pair!",
            1 => "Now turn up the card that goes with it.",
            _ => "Not a pair. Remember both, then turn up the next card.",
        };
        self.refocus(spot);
    }

    fn activate_pair(&mut self, spot: Spot) {
        if self.role(spot.zone) == ZoneRole::Discard {
            let alone = self.selected.map(|picked| Action::Remove(picked.zone));
            if alone.is_some_and(|action| self.apply(action)) {
                self.selected = None;
                self.message = "Single card removed.";
            }
            return;
        }
        if !self.pair_card(spot) {
            if let Some(first) = self.selected {
                self.play_pair(first, spot);
            }
            return;
        }
        self.stop_finish();
        self.focus = spot;
        let first = self.selected;
        if first.is_some_and(|first| self.play_pair(first, spot)) {
            return;
        }
        // A card that can leave alone or with others waits for a second press.
        let choice = first.is_none_or(|first| !Self::same_pile(first, spot))
            && self.game.can_apply(Action::Remove(spot.zone))
            && self.game.legal_actions().iter().any(
                |action| matches!(*action, Action::Pair(a, b) if a == spot.zone || b == spot.zone),
            );
        if choice {
            self.selected = Some(spot);
            self.message = "Press it again to take it alone, or choose the other card.";
        } else if self.apply(Action::Remove(spot.zone)) {
            self.selected = None;
            self.refocus(spot);
            self.message = "Single card removed.";
        } else if let Some(first) = first {
            if Self::same_pile(first, spot) {
                self.cancel();
            } else {
                crate::feedback::rejected();
                self.message = "Those cards do not make a pair. Choose another card or press Esc.";
            }
        } else {
            self.selected = Some(spot);
            let thirteen = self
                .game
                .spec()
                .pair
                .as_ref()
                .is_some_and(|rule| matches!(rule.matching, PairMatch::Sum(13)));
            self.message = if thirteen {
                "Choose a card that makes 13."
            } else {
                "Choose a matching card."
            };
        }
    }

    /// Whether nothing covers this card in a game where a press plays it.
    fn is_open_card(&self, spot: Spot) -> bool {
        match self.role(spot.zone) {
            ZoneRole::Tableau | ZoneRole::Reserve => {
                spot.index + 1 == self.game.zone(spot.zone).len()
            }
            ZoneRole::Pyramid => self.game.can_lift(spot.zone, 1),
            _ => false,
        }
    }

    /// The move that a press on `zone` makes, or a drag from there `onto` a pile,
    /// and how many cards it takes.
    fn press_play(&self, zone: ZoneId, onto: Option<ZoneId>) -> Option<(Action, usize)> {
        let actions = self.game.legal_actions();
        actions.into_iter().find_map(|action| match action {
            Action::Move { from, count, to }
                if from == zone && onto.is_none_or(|onto| onto == to) =>
            {
                Some((action, count.into()))
            }
            _ => None,
        })
    }

    /// One press plays a column's top card on the pile the rules allow. Meant for
    /// games with a single target pile and one-card moves (Golf).
    fn play_on_click(&mut self, spot: Spot) {
        self.selected = None;
        let zone = spot.zone;
        if !self.is_open_card(spot) {
            crate::feedback::rejected();
            self.message = if self.game.spec().first_of(ZoneRole::Pyramid).is_some() {
                "Only a card with nothing on it can be played."
            } else {
                "Only the top card of a column can be played."
            };
            return;
        }
        let play = self.press_play(zone, None);
        if play.is_some_and(|(action, _)| self.apply(action)) {
            self.refocus(spot);
            self.message = "Card moved.";
        } else {
            crate::feedback::rejected();
            self.message = "That card does not fit on the last one played.";
        }
    }

    fn uses_pair_gestures(&self) -> bool {
        self.activation == Activation::Pair
    }

    fn is_discard_target(&self, spot: Spot) -> bool {
        self.game
            .spec()
            .pair
            .as_ref()
            .is_some_and(|rule| rule.requires_discard_target() && self.role(spot.zone) == rule.to)
    }

    pub fn uses_group_selection(&self) -> bool {
        self.game.spec().group_rule().is_some()
    }

    pub fn group_selection(&self) -> &[ZoneId] {
        &self.group
    }

    pub fn group_ready(&self) -> bool {
        self.group_action()
            .is_some_and(|action| self.game.can_apply(action))
    }

    /// Removes the selected cards; some games also take a card by itself.
    fn group_action(&self) -> Option<Action> {
        match self.group[..] {
            [one] => Some(Action::Remove(one)),
            _ => GroupSlots::new(&self.group).map(Action::RemoveGroup),
        }
    }

    /// This is deliberately separate from selecting a card, for mouse and keyboard.
    pub fn confirm_group(&mut self) {
        if !self.uses_group_selection() {
            return;
        }
        self.stop_autoplay();
        self.stop_finish();
        if self.group_action().is_some_and(|action| self.apply(action)) {
            self.message = "Group removed.";
        } else {
            crate::feedback::rejected();
            self.message = "That group is not legal. Change the selection or press Esc.";
        }
    }

    fn select_group_card(&mut self, spot: Spot) {
        self.focus = spot;
        if self.role(spot.zone) == ZoneRole::Discard {
            self.confirm_group();
        } else if spot.index == 0 && self.game.can_pick_group(spot.zone) {
            if let Some(at) = self.group.iter().position(|&zone| zone == spot.zone) {
                self.group.remove(at);
            } else if self.group.len() < MAX_GROUP_SLOTS {
                self.group.push(spot.zone);
            }
            self.message = if self.group_ready() {
                "Group ready. Click the discard pile or press Enter."
            } else {
                "Choose cards to make a group. Esc clears the selection."
            };
        }
    }

    /// The zone and first card index a drag from `spot` would carry, if any.
    pub fn lift(&self, spot: Spot) -> Option<(ZoneId, usize)> {
        if self.uses_group_selection() {
            return None;
        }
        if self.uses_pair_gestures() {
            return self.pair_card(spot).then_some((spot.zone, spot.index));
        }
        match self.activation {
            // The card is face down until it is played.
            Activation::Forced => return None,
            Activation::PlayOnClick => {
                let count = self
                    .press_play(spot.zone, None)
                    .map_or(1, |(_, count)| count);
                let from = self.game.zone(spot.zone).len().checked_sub(count)?;
                return self.is_open_card(spot).then_some((spot.zone, from));
            }
            _ => {}
        }
        if self.lifts_alone(spot) {
            return Some((spot.zone, spot.index));
        }
        let (zone, count) = self.source(spot)?;
        Some((zone, self.game.zone(zone).len() - count))
    }

    /// Whether a drag takes this card out from under those that lie on it.
    pub fn lifts_alone(&self, spot: Spot) -> bool {
        // A raised card stays in its pile, so there is nowhere to drag it.
        self.buried_draw_index(spot).is_some()
            && !self.game.spec().raise_buried
            && self.source(spot).is_none()
    }

    /// Whether a click makes the whole move.
    pub fn plays_on_press(&self) -> bool {
        matches!(
            self.activation,
            Activation::Forced | Activation::PlayOnClick
        )
    }

    /// Whether a press on this card takes it off the table.
    fn takes_alone(&self, spot: Spot) -> bool {
        let rule = self.game.spec().pair.as_ref();
        rule.is_some_and(|rule| !rule.requires_discard_target())
            && self.game.can_apply(Action::Remove(spot.zone))
    }

    /// Keep mandatory click actions (including lone removals) in drag mode.
    pub fn needs_drag(&self, spot: Spot) -> bool {
        if self.role(spot.zone) == ZoneRole::Stock
            || self.plays_on_press()
            || self.lifts_alone(spot)
        {
            return false;
        }
        let alone = self.takes_alone(spot)
            || self.uses_pair_gestures() && self.role(spot.zone) == ZoneRole::Discard;
        if alone {
            return false;
        }
        if let Some(selected) = self.selected {
            return self.buried_draw_index(selected).is_none();
        }
        self.lift(spot).is_some()
    }

    /// Probe the same source and destination as activate, without committing
    /// any speculative moves. Count destinations, not paths to the same pile.
    pub fn only_target(&self) -> Option<Spot> {
        let picked = self.selected?;
        let from = picked.zone;
        // The card can also leave alone, so the player has to choose.
        if self.uses_pair_gestures() && self.game.can_apply(Action::Remove(from)) {
            return None;
        }
        let mut targets = (0..self.piles.len()).map(|i| self.at(i)).filter(|&target| {
            let to = target.zone;
            if from == to {
                return false;
            }
            if self.uses_pair_gestures() {
                return self.pair_play(picked, target).is_some();
            }
            if self.is_discard_target(target) {
                return self.game.can_apply(Action::Remove(from));
            }
            if let Some(index) = self.buried_draw_index(picked) {
                return self
                    .game
                    .can_apply(Action::ExtractBuried { from, index, to });
            }
            self.source(picked).is_some_and(|(_, n)| {
                let count = n as u8;
                self.game
                    .can_apply(Action::Pair(from.min(to), from.max(to)))
                    || self.game.can_apply(Action::Move { from, count, to })
                    || (self.game.can_lift_compound(from, n)
                        && self
                            .game
                            .can_apply(Action::CompoundMove { from, count, to }))
            })
        });
        let first = targets.next()?;
        targets.next().is_none().then_some(first)
    }

    /// A drag from one pile dropped on another: pick up `from` and play it on
    /// `to`, exactly as two clicks would.
    pub fn transfer(&mut self, from: Spot, to: Spot) {
        self.stop_autoplay();
        if self.game.spec().is_memory() {
            // A slip of the pointer: only a press on a card turns it.
            return;
        }
        if self.uses_pair_gestures() {
            self.selected = None;
            self.stop_finish();
            if !self.play_pair(from, to) {
                crate::feedback::rejected();
                self.message = "Those cards do not make a pair.";
            }
            return;
        }
        // Only cards that can be lifted travel; the stock is never a target.
        // Clock's next card is hidden, so it moves without being lifted.
        let travels = self.activation == Activation::Forced || self.lift(from).is_some();
        if !travels || self.role(to.zone) == ZoneRole::Stock {
            crate::feedback::rejected();
            self.message = "Not a legal move.";
            return;
        }
        self.selected = None;
        if self.plays_on_press() {
            // A press alone would play the card, wherever it was dropped.
            self.stop_finish();
            let play = self.press_play(from.zone, Some(to.zone));
            if play.is_some_and(|(action, _)| self.apply(action)) {
                self.refocus(from);
                self.message = "Card moved.";
            } else {
                crate::feedback::rejected();
                self.message = "Not a legal move.";
            }
            return;
        }
        self.activate(from);
        if self.selected == Some(from) {
            self.activate(to);
        }
        // A rejected drop returns the cards; nothing stays picked up.
        if self.selected.take().is_some() {
            self.message = "Not a legal move.";
        }
    }

    fn apply(&mut self, action: Action) -> bool {
        self.execute(action).is_ok()
    }

    /// Play a move for Auto, which does not make a fresh deal the player's own.
    fn apply_for_auto(&mut self, action: Action) -> bool {
        let touched = self.touched;
        let applied = self.apply(action);
        self.touched = touched;
        applied
    }

    /// Apply an engine-validated board action and extend the same timeline
    /// used by the desktop controller. Invalid actions leave it untouched.
    pub fn execute(&mut self, action: Action) -> Result<(), solgame_core::engine::IllegalMove> {
        let before = StockShape::of(&self.game);
        let staged = Supermove::plan(&self.game, action, self.supermove_speed);
        self.supermove = None;
        let events = self.game.apply(action)?;
        self.supermove = staged.filter(|plan| plan.matches(&self.game));
        self.queue_motions(&before, &events);
        if let Some(scores) = &mut self.scoring {
            scores.truncate(self.game.move_count());
            let next = scores
                .last()
                .copied()
                .and_then(|score| score.after(self.game.spec(), &events))
                .expect("a scored deal has one score per accepted action");
            scores.push(next);
        }
        self.group.clear();
        crate::feedback::applied(&self.game, &events);
        self.serial += 1;
        self.touched = true;
        *self.last_move.borrow_mut() =
            announcer::move_phrase(&self.game, &events).map(|text| LastMove {
                moves: self.game.move_count(),
                focus: None,
                text,
            });
        if self.game.move_count() == 1 {
            self.attempt.set_clock_paused(false);
        }
        self.timeline.truncate(self.game.move_count() - 1);
        if self.timeline.len() < MAX_ACTIONS {
            self.timeline.push(action);
        }
        Ok(())
    }

    fn queue_motions(&mut self, before: &StockShape, events: &[Event]) {
        if before.dealt_a_row_to(&StockShape::of(&self.game)) {
            self.motions.push(TableMotion::StockRow);
        }
        self.motions.extend(
            table_motion::swept_runs(&self.game, events)
                .into_iter()
                .map(TableMotion::Swept),
        );
    }

    /// What the last board changes ask the desktop to animate, once.
    pub fn take_motions(&mut self) -> Vec<TableMotion> {
        std::mem::take(&mut self.motions)
    }

    /// Whether Auto, double and right click send safe cards home here.
    pub fn safe_home(&self) -> bool {
        desktop::profile(self.game.spec()).safe_home
    }

    /// The desktop arms staged motion only when it can animate a settled board.
    pub fn set_supermove_speed(&mut self, scale: f32) {
        self.supermove_speed = scale;
    }

    pub fn supermove_frame(&self) -> Option<Frame<'_>> {
        self.supermove.as_ref()?.frame(&self.game)
    }

    pub fn advance_supermove(&mut self, dt: f32, skip: bool) {
        if let Some(motion) = &mut self.supermove {
            if skip || !motion.advance(dt) {
                self.supermove = None;
            }
        }
    }

    /// The unfinished attempt as a generic save.
    pub fn save(&self) -> io::Result<SaveGame> {
        if self.attempt.has_won() || self.game.is_won() {
            return Err(other("Only unfinished attempts can be saved"));
        }
        if self.timeline.len() < self.game.move_count() {
            return Err(other("This deal exceeds the checkpoint move limit"));
        }
        Ok(SaveGame {
            deal: self.game.deal_id(),
            attempt: self.attempt.id().to_bytes(),
            elapsed_ms: self.attempt.elapsed_ms(),
            standard_score: self.scoring_mode() == ScoringMode::Standard,
            actions: self.timeline[..self.game.move_count()].to_vec(),
        })
    }

    pub fn from_save(save: SaveGame, history: &History) -> io::Result<Self> {
        Self::from_save_with_clock(save, history, Arc::new(SystemClock))
    }

    /// Replay the same save, advancing its stored elapsed time on the host clock.
    pub fn from_save_with_clock(
        save: SaveGame,
        history: &History,
        clock: Arc<dyn Clock>,
    ) -> io::Result<Self> {
        let attempt =
            AttemptId::from_bytes(&save.attempt).ok_or_else(|| other("Save has no attempt id"))?;
        if history.get(attempt)?.is_some() {
            return Err(other("This saved attempt already won; start a fresh deal"));
        }
        let mode = match save.deal.game.as_str() {
            klondike::VEGAS_DRAW1 | klondike::VEGAS_DRAW3 => ScoringMode::Vegas,
            _ if save.standard_score => ScoringMode::Standard,
            _ => ScoringMode::None,
        };
        let mut scores = Vec::new();
        let game = save
            .replay_observed(|game, events| {
                if mode == ScoringMode::None {
                    return;
                }
                if scores.is_empty() {
                    scores.extend(Score::start(game.spec(), mode));
                }
                let next = scores.last().and_then(|s| s.after(game.spec(), events));
                scores.extend(next);
            })
            .map_err(|e| other(&e.to_string()))?;
        if mode != ScoringMode::None && scores.is_empty() {
            scores.extend(Score::start(game.spec(), mode));
        }
        let mut table = Self::from_game(game, |deal| {
            Attempt::resume_with_clock(attempt, deal, save.elapsed_ms, clock)
        })?;
        table.scoring = (mode != ScoringMode::None).then_some(scores);
        table.timeline = save.actions;
        table.touched = true;
        table.message = "Saved deal resumed.";
        Ok(table)
    }

    /// Poll after applying frame input and automatic moves. Undo resets only
    /// the transition detector, not the identity or original statistics.
    pub fn observe_win(&mut self) -> Option<Win> {
        let won = self.game.is_won();
        let was_won = std::mem::replace(&mut self.observed_win, won);
        (won && !was_won).then(|| {
            let (score, natural) = (self.score(), self.natural_score());
            self.attempt
                .won_with_score(self.game.move_count() as u64, |elapsed_ms| {
                    Self::recorded_score(score, elapsed_ms).or(Some(natural))
                })
        })
    }

    pub fn set_clock_paused(&mut self, pause: bool) {
        self.attempt
            .set_clock_paused(pause || self.game.move_count() == 0);
    }

    pub fn move_stamp(&self) -> (AttemptId, usize) {
        (self.attempt.id(), self.game.move_count())
    }

    pub fn progress(&self) -> Win {
        let mut record = self.attempt.progress(self.game.move_count() as u64);
        record.score = Self::recorded_score(self.score(), record.elapsed_ms)
            .or_else(|| Some(self.natural_score()));
        record
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        let moves = self.game.move_count();
        let open = !self.game.is_won() && !self.attempt.has_won() && moves > 0;
        (self.attempt.id(), open.then(|| self.progress()))
    }

    /// Whether leaving this deal counts as abandoning it. A deal in which only
    /// Auto has moved cards does not, unless Auto played it to its end.
    pub fn counts_as_played(&self) -> bool {
        self.touched || (self.game.spec().clock.is_some() && !self.game.clock_can_turn())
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
        } else if let Some(plan) = assist::finish_plan(&self.game) {
            self.finish = plan.into();
            self.pause_autoplay();
            self.selected = None;
            self.message = "Finishing. Press Esc or click to stop.";
        } else {
            self.message = "No complete finish available.";
        }
    }

    pub fn tick_finish(&mut self) {
        if let Some(action) = self.finish.pop_front() {
            if self.apply(action) {
                self.refocus(self.focus);
            } else {
                self.finish.clear();
                self.message = "Finish stopped: the board has changed.";
            }
        }
    }

    pub fn change_pile(&mut self, step: i32) {
        let count = self.piles.len() as i32;
        let mut n = (self.ordinal(self.focus) as i32 + step).rem_euclid(count);
        let mut spot = self.at(n as usize);
        if step != 0 {
            // Stop after one lap when nothing is available.
            for _ in 0..count {
                if self.is_available(spot) {
                    break;
                }
                n = (n + step.signum()).rem_euclid(count);
                spot = self.at(n as usize);
            }
        }
        self.focus = spot;
    }

    /// Whether the up and down keys should move from the focused pile to
    /// another row, as in Pyramid, rather than deeper into a column.
    pub fn moves_by_rows(&self) -> bool {
        self.uses_pair_gestures() && !self.is_fanned(self.focus.zone)
    }

    /// Move focus to the nearest available pile in the row above or below, then
    /// the nearest column: `rect_of` gives where each pile is drawn. Columns and
    /// the stock are not part of any row, and focus on the pyramid or grid stays
    /// there.
    pub fn change_row(&mut self, down: bool, rect_of: impl Fn(ZoneId) -> Option<Rect>) {
        let Some(here) = rect_of(self.focus.zone) else {
            return;
        };
        let from = self.role(self.focus.zone);
        let on_playfield = matches!(from, ZoneRole::Pyramid | ZoneRole::Tableau);
        let target = (0..self.piles.len())
            .map(|n| self.at(n))
            .filter(|&spot| {
                let role = self.role(spot.zone);
                spot.zone != self.focus.zone
                    && role != ZoneRole::Stock
                    && (!on_playfield || role == from)
                    && !self.is_fanned(spot.zone)
                    && self.is_available(spot)
            })
            .filter_map(|spot| Some((spot, rect_of(spot.zone)?)))
            .filter(|(_, rect)| {
                if down {
                    rect.y > here.y
                } else {
                    rect.y < here.y
                }
            })
            .min_by(|(_, a), (_, b)| {
                let distance = |r: &Rect| ((r.y - here.y).abs(), (r.x - here.x).abs());
                let (ay, ax) = distance(a);
                let (by, bx) = distance(b);
                ay.total_cmp(&by).then_with(|| ax.total_cmp(&bx))
            });
        if let Some((spot, _)) = target {
            self.focus = spot;
        }
    }

    pub fn change_depth(&mut self, step: i32) {
        let zone = self.focus.zone;
        if self.role(zone) != ZoneRole::Tableau
            && !self.cell_has_depth(zone)
            && !self.home_has_depth(zone)
            && !(self.role(zone) == ZoneRole::Reserve && self.reserve_gives_runs())
        {
            return;
        }
        let cards = self.game.zone(self.focus.zone);
        if let Some(first) = cards.iter().position(|c| c.face_up) {
            let last = cards.len() - 1;
            self.focus.index =
                (self.focus.index as i32 + step).clamp(first as i32, last as i32) as usize;
        }
    }

    pub fn autoplay_enabled(&self) -> bool {
        self.auto.enabled
    }

    /// Whether a running Auto has more work to check without player input.
    /// Auto can stay visibly On while stalled at this exact move count; that
    /// does not justify continuously drawing the same board. A move, a
    /// resumed Auto or a changed reveal policy makes it eligible again.
    pub fn autoplay_pending(&self) -> bool {
        self.autoplay
            && !self.game.is_won()
            && self.selected.is_none()
            && self.group.is_empty()
            && self.supermove.is_none()
            && !self.auto.stalled(self.game.move_count())
    }

    /// The preference follows the session. A loaded checkpoint is left paused.
    pub fn inherit_autoplay(&mut self, choice: bool, new_deal: bool) {
        self.auto.inherit(&mut self.autoplay, choice, new_deal);
    }

    pub(crate) fn stop_autoplay(&mut self) {
        self.auto.interrupt(&mut self.autoplay);
    }

    fn pause_autoplay(&mut self) {
        self.auto.pause(&mut self.autoplay);
    }

    pub fn toggle_autoplay(&mut self) {
        self.begin_command();
        self.stop_finish();
        self.inherit_autoplay(!self.auto.enabled, true);
        self.selected = None;
        self.message = if self.auto.enabled {
            "Safe autoplay on."
        } else {
            "Safe autoplay off."
        };
    }

    /// Play safe cards again after an undo or redo paused Auto, once the
    /// usual delay has passed.
    pub fn resume_autoplay(&mut self) {
        self.auto.resume(&mut self.autoplay);
    }

    /// Clock turns follow the player's animation speed; safe moves elsewhere
    /// keep their steady pace.
    pub fn set_animation_scale(&mut self, scale: f32) {
        if self.game.spec().clock.is_some() {
            self.auto.follow_speed(scale);
        }
    }

    /// Permit forced reveals without enabling, resuming, or repacing Auto.
    pub fn set_forced_reveals(&mut self, enabled: bool) {
        if self.allow_forced_reveals != enabled {
            self.allow_forced_reveals = enabled;
            self.auto.clear_stall();
        }
    }

    fn try_forced_reveal(&mut self) -> bool {
        // Clock never offers a choice, so Auto plays it to the end. Elsewhere
        // turning a hidden card is up to the player's preference.
        let clock = self.game.spec().clock.is_some();
        if !clock && !self.allow_forced_reveals {
            return false;
        }
        if clock && !self.game.clock_can_turn() {
            self.pause_autoplay();
            return true;
        }
        let (action, message) = match assist::forced_reveal_action(&self.game) {
            Some(assist::ForcedReveal::Clock(action)) => (action, "Forced card turned."),
            Some(assist::ForcedReveal::Refill(action)) => {
                (action, "Forced move refilled the pile.")
            }
            None => return false,
        };
        if !self.apply_for_auto(action) {
            return false;
        }
        self.refocus(self.focus);
        self.message = message;
        // Never ask Clock to resolve the rank of the next hidden card just
        // to decide whether to stop. Refill games only enumerate visible moves.
        if self.game.is_won()
            || if clock {
                !self.game.clock_can_turn()
            } else {
                self.game.legal_actions().is_empty()
            }
        {
            self.pause_autoplay();
        }
        true
    }

    /// Pause while the desktop owns input, and never catch up missed ticks.
    pub fn advance_autoplay(&mut self, now: f64, blocked: bool) {
        if self.auto.ready(
            &mut self.autoplay,
            now,
            blocked
                || self.selected.is_some()
                || !self.group.is_empty()
                || self.supermove.is_some(),
            self.game.is_won(),
        ) {
            self.tick_autoplay();
        }
    }

    pub fn tick_autoplay(&mut self) {
        if self.is_finishing()
            || !self.autoplay
            || self.selected.is_some()
            || !self.group.is_empty()
            || self.auto.stalled(self.game.move_count())
        {
            return;
        }

        if self.try_forced_reveal() {
            return;
        }

        // A fully visible board may have a complete win using only the proven
        // action family. Never use a stale or partial plan. Otherwise a single
        // card may go home once the rules show that it has no other use.
        let visible = self.game.view().zones.iter().all(|zone| {
            (zone.role != ZoneRole::Stock || zone.cards.is_empty())
                && zone.cards.iter().all(|card| card.face_up)
        });
        let action = visible
            .then(|| assist::proven_finish(&self.game))
            .flatten()
            .and_then(|plan| plan.first().copied())
            .or_else(|| assist::final_fan_home_action(&self.game))
            .or_else(|| {
                (!self.just_took_back())
                    .then(|| assist::safe_foundation_action(&self.game))
                    .flatten()
                    .or_else(|| assist::safe_single_removal(&self.game))
            });
        if let Some(action) = action {
            if self.apply_for_auto(action) {
                self.refocus(self.focus);
                self.message = match action {
                    Action::Pair(..) => "Safe pair removed.",
                    Action::RemoveGroup(_) => "Safe group removed.",
                    Action::Remove(_) => "Safe card removed.",
                    Action::Move { to, .. }
                        if self.game.spec().zones[to.index()].role == ZoneRole::Waste =>
                    {
                        "Safe card moved to the target."
                    }
                    Action::Move { .. } if assist::supports_pile_merge_finish(self.game.spec()) => {
                        "Safe piles merged."
                    }
                    Action::Move { .. } if self.game.spec().gap_grid().is_some() => {
                        "Safe row placement."
                    }
                    Action::Move { to, .. }
                        if self.game.spec().zones[to.index()].role == ZoneRole::Tableau =>
                    {
                        "Safe suited run collected."
                    }
                    _ => "Safe card moved to foundation.",
                };
                if self.game.is_won() {
                    self.pause_autoplay();
                }
                return;
            }
        }
        if self.game.is_won() {
            self.pause_autoplay();
        } else {
            // Stay On and wait: nothing is re-evaluated until the board changes.
            self.auto.stall(self.game.move_count());
            self.message = if assist::supports_final_fan_home(self.game.spec())
                && self
                    .game
                    .spec()
                    .manual_redeal_limit()
                    .is_some_and(|limit| self.game.redeals_used() < limit)
            {
                "No safe foundation moves. Redeals are manual."
            } else if self.safe_home() {
                "No safe foundation moves."
            } else {
                "No proven safe automatic move."
            };
        }
    }

    /// Whether the last move took a card back from a home. Auto then leaves
    /// single cards alone, so the player can put the card to use.
    fn just_took_back(&self) -> bool {
        self.game
            .move_count()
            .checked_sub(1)
            .and_then(|last| self.timeline.get(last))
            .is_some_and(|action| {
                matches!(*action, Action::Move { from, .. }
                    if self.role(from) == ZoneRole::Foundation)
            })
    }

    /// Pointer moves never inherit keyboard selection. Prefer a single
    /// foundation transfer over a tableau run when both are legal.
    pub fn quick_move_at(&mut self, spot: Spot, foundation: bool, tableau: bool) -> bool {
        if self.plays_on_press()
            || self.uses_pair_gestures()
            || matches!(self.role(spot.zone), ZoneRole::Foundation | ZoneRole::Stock)
        {
            return false;
        }
        let Some((from, count)) = self.source(spot) else {
            return false;
        };
        if self.role(from) == ZoneRole::Waste && spot.index + 1 != self.game.zone(from).len() {
            return false;
        }
        let home = (foundation && count == 1)
            .then(|| assist::foundation_action(&self.game, from))
            .flatten();
        let action = home.or_else(|| {
            let count = u8::try_from(count).ok()?;
            if !tableau {
                return None;
            }
            self.game
                .spec()
                .zones_of(ZoneRole::Tableau)
                .into_iter()
                .map(|to| Action::Move { from, count, to })
                .find(|&action| self.game.can_apply(action))
        });
        if !action.is_some_and(|a| self.apply(a)) {
            return false;
        }
        self.stop_autoplay();
        self.stop_finish();
        self.selected = None;
        self.refocus(self.focus);
        self.message = if home.is_some() {
            "Card moved to foundation."
        } else {
            "Moved to tableau."
        };
        true
    }

    pub fn quick_move(&mut self) {
        self.stop_autoplay();
        self.stop_finish();
        let spot = self.selected.unwrap_or(self.focus);
        let exposed = self.role(spot.zone) != ZoneRole::Tableau
            || spot.index + 1 == self.game.zone(spot.zone).len();
        if !exposed || self.source(spot).is_none() {
            return;
        }
        if let Some(action) = assist::foundation_action(&self.game, spot.zone) {
            if self.apply(action) {
                self.selected = None;
                self.refocus(self.focus);
                self.message = "Card moved to foundation.";
            }
        } else if self.safe_home() {
            crate::feedback::rejected();
            self.message = "That card cannot move to its foundation.";
        }
    }

    pub fn cancel(&mut self) {
        self.supermove = None;
        self.group.clear();
        self.stop_autoplay();
        self.stop_finish();
        self.selected = None;
        self.message = "Selection cleared.";
    }

    fn deal_row_waits_for_a_gap(&self) -> bool {
        let spec = self.game.spec();
        spec.deal_row.is_some_and(|row| row.require_no_empty)
            && spec
                .first_of(ZoneRole::Stock)
                .is_some_and(|stock| !self.game.zone(stock).is_empty())
            && spec
                .zones_of(ZoneRole::Tableau)
                .into_iter()
                .any(|zone| self.game.zone(zone).is_empty())
    }

    pub fn draw(&mut self) {
        self.stop_autoplay();
        let spec = self.game.spec();
        if !spec.has_manual_stock() {
            return;
        }
        let fallback = if spec.has_manual_redeal() {
            Action::Redeal
        } else if spec.has_manual_fill() {
            Action::Fill
        } else {
            Action::Draw
        };
        let action = self.stock_action().unwrap_or(fallback);
        let turned = self.game.turns_wastes_next();
        let gather = self.game.spec().gather.as_ref();
        let redeals_all = gather.is_some_and(|gather| gather.with_stock);
        let blocked = self.game.check(action) == Err(IllegalMove::DoesNotFit);
        self.stop_finish();
        self.selected = None;
        self.message = if self.apply(action) {
            if self.role(self.focus.zone) == ZoneRole::Waste
                || action == Action::Redeal
                || (self.game.spec().pair.is_some() && action == Action::DealRow)
            {
                self.refocus(self.focus);
            }
            self.settle_focus();
            // Nothing is called when the waste is only turned over.
            let turned_card = |waste| !self.game.zone(waste).is_empty();
            let waste = self.game.spec().first_of(ZoneRole::Waste);
            let called = self
                .game
                .called_rank()
                .filter(|_| waste.is_some_and(turned_card));
            match action {
                Action::DealRow if turned => "The wastes are the stock again.",
                Action::DealRow => "Stock row dealt.",
                Action::Fill => "Grid filled.",
                Action::Redeal if self.game.spec().turns_down() => {
                    "The top cards are at the bottom."
                }
                Action::Redeal if self.game.spec().rotations.is_some() => {
                    "The bottom cards are on top."
                }
                Action::Redeal if redeals_all => "The cards are dealt again.",
                Action::Redeal => "Loose cards redealt.",
                _ => called.map_or("Stock played.", announcer::rank_name),
            }
        } else {
            crate::feedback::rejected();
            match action {
                Action::Fill => "Nothing to fill.",
                Action::Redeal
                    if self.game.spec().manual_redeal_limit() == Some(self.game.redeals_used()) =>
                {
                    if self.game.spec().rotations.is_some() {
                        "No turns left."
                    } else {
                        "No redeals left."
                    }
                }
                Action::Redeal if self.game.spec().has_unlimited_redeal() => {
                    "Redeal would leave the fans unchanged."
                }
                Action::Redeal if self.game.spec().rotations.is_some() => {
                    "No pile has cards that can change places."
                }
                Action::Redeal => "Play the available moves before redealing.",
                Action::Draw | Action::DealRow if blocked => "Play the turned card first.",
                _ if self.vegas_stock_exhausted() => "All Vegas stock passes used.",
                _ if self.deal_row_waits_for_a_gap() => {
                    "Fill every column before dealing a stock row."
                }
                _ if self.game.rounds_left() > Some(0) => "Finish this round first.",
                _ if self.game.rounds_left().is_some() => "No rounds left.",
                _ => "No cards to draw.",
            }
        };
    }

    pub fn undo(&mut self) {
        self.supermove = None;
        self.group.clear();
        self.serial += 1;
        self.auto.clear_stall();
        self.stop_finish();
        self.pause_autoplay();
        self.selected = None;
        self.motions = vec![TableMotion::Reverted];
        self.message = if self.game.spec().is_memory() {
            // The last turn has been told; now this is what matters.
            self.last_move.take();
            "No undo here: a card you have seen cannot be unseen."
        } else if self.game.undo() {
            "Move undone."
        } else {
            "Nothing to undo."
        };
        self.refocus(self.focus);
    }
    pub fn redo(&mut self) {
        self.supermove = None;
        self.group.clear();
        self.serial += 1;
        self.auto.clear_stall();
        self.stop_finish();
        self.pause_autoplay();
        self.selected = None;
        let before = StockShape::of(&self.game);
        self.message = if self.game.redo() {
            self.queue_motions(&before, &[]);
            "Move redone."
        } else {
            "Nothing to redo."
        };
        self.refocus(self.focus);
    }
    pub fn can_redo(&self) -> bool {
        self.game.can_redo()
    }

    /// Retire the last result before dispatch, even if the command ends up
    /// leaving both the board and focus unchanged.
    pub fn begin_command(&mut self) {
        self.command_pending = cfg!(screen_reader);
        self.clear_feedback();
    }

    /// A modal takes focus away from the table without playing a move.
    pub fn clear_feedback(&mut self) {
        self.last_move.take();
        self.message = "";
    }

    /// Consume once per frame so identical commands can be distinguished from redraws.
    pub fn take_command(&mut self) -> bool {
        std::mem::take(&mut self.command_pending)
    }

    /// What a screen reader or the status bar says now: the last move while it is
    /// fresh, then where focus is. Rebuilt only when focus, selection or the
    /// board changes, so redraws and animation frames never repeat it.
    pub fn announcement(&self) -> String {
        // The sentence belongs to the focus the player had when the move finished;
        // the first read pins it, and any later focus change retires it.
        let moved = {
            let mut last = self.last_move.borrow_mut();
            match last.as_mut() {
                Some(m) if m.moves == self.game.move_count() => {
                    let pinned = *m.focus.get_or_insert(self.focus);
                    if pinned == self.focus && self.selected.is_none() {
                        Some(m.text.clone())
                    } else {
                        // Returning to this pile must not revive an old move.
                        last.take();
                        None
                    }
                }
                _ => None,
            }
        };
        let key = [
            self.serial,
            self.focus.zone.index() as u64,
            self.focus.index as u64,
            self.game.move_count() as u64,
            self.selected.map_or(0, |s| s.zone.index() as u64 + 1),
            self.selected.map_or(0, |s| s.index as u64 + 1),
            u64::from(moved.is_some()),
            self.group.iter().fold(0_u64, |key, zone| {
                key.rotate_left(7) ^ (zone.index() as u64 + 1)
            }),
        ]
        .into_iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, v| {
            (h ^ v).wrapping_mul(0x0100_0000_01b3)
        });
        let mut announcer = self.announcer.borrow_mut();
        announcer
            .text(key, || {
                let here = announcer::here_phrase(
                    &self.game,
                    (self.focus.zone, self.focus.index),
                    self.selected
                        .map(|held| (held.zone, held.index))
                        .or_else(|| {
                            self.group
                                .contains(&self.focus.zone)
                                .then_some((self.focus.zone, 0))
                        }),
                );
                match moved {
                    Some(text) => format!("{text}. {here}"),
                    None => here,
                }
            })
            .to_owned()
    }

    fn buried_draw_index(&self, spot: Spot) -> Option<u16> {
        let index = u16::try_from(spot.index).ok()?;
        self.game
            .can_extract_buried(spot.zone, index)
            .then_some(index)
    }

    /// Where the player fills a table, a press on an empty place puts the open card
    /// there.
    fn place_next_card(&mut self, to: ZoneId) -> bool {
        let spec = self.game.spec();
        let Some(from) = spec.first_of(ZoneRole::Waste) else {
            return false;
        };
        let action = Action::Move { from, to, count: 1 };
        (spec.hands.is_some() || spec.removes_when_full)
            && self.game.can_apply(action)
            && self.apply(action)
    }

    pub fn activate(&mut self, spot: Spot) {
        self.stop_autoplay();
        if self.uses_group_selection() {
            self.select_group_card(spot);
            return;
        }
        if self.role(spot.zone) == ZoneRole::Stock && !self.game.spec().has_manual_stock() {
            return;
        }
        if self.game.spec().is_memory() {
            self.turn_up(spot);
            return;
        }
        if self.uses_pair_gestures() {
            if self.role(spot.zone) == ZoneRole::Stock {
                // An open stock card pairs with a card picked first, or goes alone.
                if let Some(first) = self.selected {
                    if self.play_pair(first, spot) {
                        return;
                    }
                } else if self.pair_card(spot) && self.apply(Action::Remove(spot.zone)) {
                    self.refocus(spot);
                    self.message = "Single card removed.";
                    return;
                }
                self.refocus(spot);
                self.draw();
            } else {
                self.activate_pair(spot);
            }
            return;
        }
        if !self.is_available(spot) {
            return;
        }
        self.stop_finish();
        self.focus = spot;
        let turn = Action::TurnLastReserve(spot.zone);
        if self.selected.is_none() && self.game.can_apply(turn) && self.apply(turn) {
            self.message = "Card turned up.";
            return;
        }
        // A clock-style game has one forced move: any press plays it.
        if self.activation == Activation::Forced {
            self.selected = None;
            if let [action] = self.game.legal_actions()[..] {
                if self.apply(action) {
                    self.follow_clock();
                    self.message = "Card turned.";
                    return;
                }
            }
            self.message = "No move left.";
            return;
        }
        if self.role(spot.zone) == ZoneRole::Stock {
            self.draw();
            return;
        }
        if self.activation == Activation::PlayOnClick {
            self.play_on_click(spot);
            return;
        }
        if self.is_discard_target(spot) {
            let removed = self
                .selected
                .filter(|&source| self.source(source).is_some())
                .is_some_and(|source| self.apply(Action::Remove(source.zone)));
            if removed {
                self.selected = None;
                self.message = "Card discarded.";
            } else {
                self.message = "Choose a lower card with a higher exposed card of the same suit.";
            }
            return;
        }
        let Some(picked) = self.selected else {
            if self.takes_alone(spot) && self.apply(Action::Remove(spot.zone)) {
                self.message = "Single card removed.";
            } else if self.source(spot).is_some() {
                self.selected = Some(spot);
                self.message = "Choose a destination.";
            } else if self.buried_draw_index(spot).is_some() && self.game.spec().raise_buried {
                self.selected = Some(spot);
                self.message = "Press this fan again to bring the card to the top. Esc cancels.";
            } else if self.buried_draw_index(spot).is_some() {
                self.selected = Some(spot);
                self.message = if self.game.spec().plays_buried_freely() {
                    "Choose a destination."
                } else {
                    "Buried draw: choose a destination. Esc cancels."
                };
            } else if self.place_next_card(spot.zone) {
                self.message = "Card placed.";
            } else {
                self.message = "No face-up card here.";
            }
            return;
        };
        let raises = self
            .buried_draw_index(picked)
            .filter(|_| self.game.spec().raise_buried);
        if let (true, Some(index)) = (Self::same_pile(picked, spot), raises) {
            let (from, to) = (picked.zone, picked.zone);
            if self.apply(Action::ExtractBuried { from, index, to }) {
                self.selected = None;
                self.refocus(spot);
                self.message = "The card is on top. That was the only time in this game.";
            }
            return;
        }
        let runs = self.source(picked).is_some();
        if raises.is_some() && !runs {
            // Another pile means something else than the one raise. A card that
            // can be dragged is not picked up here, as clicks may not drop it.
            self.cancel();
            if self.source(spot).is_none() {
                self.activate(spot);
            }
            return;
        }
        if Self::same_pile(picked, spot) {
            self.cancel();
            return;
        }
        if let Some(index) = self.buried_draw_index(picked).filter(|_| !runs) {
            if self.apply(Action::ExtractBuried {
                from: picked.zone,
                index,
                to: spot.zone,
            }) {
                self.selected = None;
                self.refocus(spot);
                self.message = if self.game.spec().plays_buried_freely() {
                    "Card played."
                } else {
                    "Buried draw used."
                };
            } else {
                crate::feedback::rejected();
                self.message = "Choose another destination or press Esc.";
            }
            return;
        }
        if let Some((from, count)) = self.source(picked) {
            let action = Action::Move {
                from,
                count: count as u8,
                to: spot.zone,
            };
            let moved = self.apply(action)
                || (self.game.can_lift_compound(from, count)
                    && self.apply(Action::CompoundMove {
                        from,
                        count: count as u8,
                        to: spot.zone,
                    }));
            if moved {
                self.selected = None;
                self.refocus(spot);
                self.message = "Card moved.";
                return;
            }
            // In some games cards are moved as well as paired.
            if self.apply(Action::Pair(from.min(spot.zone), from.max(spot.zone))) {
                self.selected = None;
                self.refocus(spot);
                self.message = "Pair removed.";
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
    use solgame_core::engine::klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3};

    fn table(seed: u64) -> GenericTable {
        GenericTable::new(KLONDIKE_DRAW1, seed).unwrap()
    }
    fn column(t: &GenericTable, c: usize, index: usize) -> Spot {
        Spot {
            zone: t.game.spec().zones_of(ZoneRole::Tableau)[c],
            index,
        }
    }
    fn foundation_len(t: &GenericTable, n: usize) -> usize {
        t.game
            .zone(t.game.spec().zones_of(ZoneRole::Foundation)[n])
            .len()
    }

    fn spots(t: &GenericTable) -> Vec<Spot> {
        (0..t.piles.len()).map(|n| t.at(n)).collect()
    }

    /// Remove one pair or single card through the table's own gestures.
    fn remove_something(t: &mut GenericTable) -> bool {
        let moves = t.game.move_count();
        for a in spots(t) {
            if !t.pair_card(a) {
                continue;
            }
            t.cancel();
            t.activate(a);
            if t.game.move_count() > moves {
                return true;
            }
            for b in spots(t) {
                if a != b && t.play_pair(a, b) {
                    return true;
                }
            }
        }
        t.cancel();
        false
    }

    #[test]
    fn pair_games_skip_covered_cards_and_keep_focus_on_a_stop() {
        let mut t = GenericTable::new("giza", 3).unwrap();
        // A lap of Tab stops only on cards that can be pressed.
        for _ in 0..t.piles.len() {
            t.change_pile(1);
            assert!(t.is_available(t.focus), "focus stopped on {:?}", t.focus);
        }
        let mut removed = 0;
        while remove_something(&mut t) {
            removed += 1;
            assert!(t.is_available(t.focus), "left on {:?}", t.focus);
        }
        assert!(removed > 0);
        t.undo();
        assert!(t.is_available(t.focus));
    }

    #[test]
    fn up_and_down_move_between_grid_rows() {
        let mut t = GenericTable::new("monte-carlo", 1).unwrap();
        let board = crate::generic_board::GenericBoard::for_game(&t.game);
        let tableau = t.game.spec().zones_of(ZoneRole::Tableau);
        t.focus = Spot {
            zone: tableau[2],
            index: 0,
        };
        let start = board.slot(t.focus.zone).unwrap();
        assert!(t.moves_by_rows());
        t.change_row(true, |zone| board.slot(zone));
        let below = board.slot(t.focus.zone).unwrap();
        assert_eq!(below.x, start.x);
        assert!(below.y > start.y);
        t.change_row(false, |zone| board.slot(zone));
        assert_eq!(t.focus.zone, tableau[2]);
        // Klondike-style tables keep Up and Down for depth.
        assert!(!table(1).moves_by_rows());
    }

    #[test]
    fn row_movement_stays_on_the_pyramid_and_columns_keep_depth() {
        let mut checked = false;
        'seeds: for seed in 0..50 {
            let mut t = GenericTable::new("giza", seed).unwrap();
            let board = crate::generic_board::GenericBoard::for_game(&t.game);
            let y = |s: Spot| board.slot(s.zone).unwrap().y;
            loop {
                let open: Vec<Spot> = spots(&t)
                    .into_iter()
                    .filter(|&s| t.role(s.zone) == ZoneRole::Pyramid && t.is_available(s))
                    .collect();
                let low = open.iter().copied().max_by(|&a, &b| y(a).total_cmp(&y(b)));
                let above = low.map(|low| {
                    open.iter()
                        .map(|&s| y(s))
                        .filter(|&row| row < y(low))
                        .fold(f32::MIN, f32::max)
                });
                if let (Some(low), Some(above)) = (low, above.filter(|&row| row > f32::MIN)) {
                    t.focus = low;
                    t.change_row(false, |zone| board.slot(zone));
                    assert_eq!(t.role(t.focus.zone), ZoneRole::Pyramid);
                    assert_eq!(y(t.focus), above);
                    checked = true;
                    break 'seeds;
                }
                if !remove_something(&mut t) {
                    continue 'seeds;
                }
            }
        }
        assert!(checked, "no deal exposed two pyramid rows");

        let mut t = GenericTable::new("fourteen-out", 1).unwrap();
        t.change_pile(1);
        assert!(!t.moves_by_rows());
    }

    #[test]
    fn an_empty_stock_stays_a_stop_while_it_can_close_gaps() {
        for seed in 0..500 {
            let mut t = GenericTable::new("monte-carlo", seed).unwrap();
            let stock = t.game.spec().first_of(ZoneRole::Stock).unwrap();
            loop {
                let spot = Spot {
                    zone: stock,
                    index: 0,
                };
                if t.game.zone(stock).is_empty() && t.stock_action().is_some() {
                    assert!(t.is_available(spot));
                    return;
                }
                if !remove_something(&mut t) {
                    let moves = t.game.move_count();
                    t.draw();
                    if t.game.move_count() == moves {
                        break;
                    }
                }
            }
        }
        panic!("no deal reached an empty stock with a gap");
    }

    #[test]
    fn a_golden_golf_save_resumes_and_undoes_without_rewriting() -> io::Result<()> {
        use crate::resume::Store;
        // Written by 335ee76 with a fixed attempt ID.
        let bytes = include_bytes!("../tests/fixtures/golf.v3").as_slice();
        let root = std::env::temp_dir().join(format!("golf-golden-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        let history = History::new(root.join("history"));
        let path = root.join("save");
        let store = Store::new(path.clone());
        std::fs::write(&path, bytes)?;
        let Some(save) = store.load()? else {
            panic!("missing save")
        };
        assert_eq!(save.encode().unwrap(), bytes);
        let mut table = GenericTable::from_save(save, &history)?;
        assert_eq!(table.progress().moves, 2);
        assert_eq!(table.progress().attempt.to_bytes(), [1; 28]);
        assert!(table.progress().elapsed_ms >= 1234);
        table.undo();
        assert_eq!(table.game.move_count(), 1);
        table.redo();
        assert_eq!(table.save()?.actions.len(), 2);
        assert_eq!(std::fs::read(&path)?, bytes);
        let truncated = &bytes[..bytes.len() - 1];
        std::fs::write(&path, truncated)?;
        assert!(store.load().is_err());
        assert_eq!(std::fs::read(&path)?, truncated);
        std::fs::remove_dir_all(root)
    }

    #[test]
    fn golf_plays_a_column_card_on_one_press_and_draws_from_the_stock() {
        use solgame_core::engine::golf::GOLF_NON_WRAPPING;
        let mut t = GenericTable::new(GOLF_NON_WRAPPING, 0).unwrap();
        let columns = t.game.spec().zones_of(ZoneRole::Tableau);
        let stock = t.game.spec().first_of(ZoneRole::Stock).unwrap();
        let top = |t: &GenericTable, c: usize| Spot {
            zone: columns[c],
            index: t.game.zone(columns[c]).len() - 1,
        };
        let playable = |t: &GenericTable| {
            t.game
                .legal_actions()
                .into_iter()
                .find_map(|action| match action {
                    Action::Move { from, .. } => columns.iter().position(|&c| c == from),
                    _ => None,
                })
        };
        let column = playable(&t).expect("some column card can play on the first waste card");
        let before = t.game.zone(columns[column]).len();
        let spot = top(&t, column);
        t.activate(spot);
        assert_eq!(t.game.move_count(), 1);
        assert!(!t.announcement().contains("empty"), "{}", t.announcement());
        assert_eq!(t.game.zone(columns[column]).len(), before - 1);
        assert!(t.selected.is_none());
        // A buried card does not play.
        let buried = Spot {
            zone: columns[0],
            index: 0,
        };
        t.activate(buried);
        assert_eq!(t.game.move_count(), 1);
        t.activate(Spot {
            zone: stock,
            index: 0,
        });
        assert_eq!(t.game.move_count(), 2);
        t.undo();
        t.undo();
        assert_eq!(t.game.move_count(), 0);
    }

    #[test]
    fn every_one_press_game_also_takes_a_card_dragged_to_its_target() {
        use solgame_core::engine::registry;
        let mut dragged = 0;
        for entry in registry::entries() {
            if entry.metadata().desktop.activation != Activation::PlayOnClick {
                continue;
            }
            let id = entry.id().as_str();
            let mut t = GenericTable::new(id, 3).unwrap();
            let mut play = None;
            for _ in 0..20 {
                play = t.game.legal_actions().into_iter().find_map(|a| match a {
                    Action::Move { from, to, .. } => Some((from, to)),
                    _ => None,
                });
                if play.is_some() {
                    break;
                }
                t.draw();
            }
            let (from, to) = play.unwrap_or_else(|| panic!("{id}: no card to play"));
            let top = |t: &GenericTable, zone| Spot {
                zone,
                index: t.game.zone(zone).len().saturating_sub(1),
            };
            let (card, target) = (top(&t, from), top(&t, to));
            assert_eq!(t.lift(card), Some((from, card.index)), "{id}");
            assert!(!t.needs_drag(card), "{id}: a click still plays");
            let moves = t.game.move_count();
            // Dropped on a pile that takes no cards, it goes back.
            let elsewhere = t
                .game
                .spec()
                .zones_of(t.role(from))
                .into_iter()
                .find(|&zone| zone != from)
                .unwrap();
            t.transfer(card, top(&t, elsewhere));
            assert_eq!(t.game.move_count(), moves, "{id}");
            let face = t.game.zone(from)[card.index].card;
            t.transfer(card, target);
            assert_eq!(t.game.move_count(), moves + 1, "{id}");
            assert_eq!(t.game.zone(to).last().unwrap().card, face, "{id}");
            dragged += 1;
        }
        assert!(dragged >= 10, "{dragged}");
    }

    #[test]
    fn a_row_of_several_cards_is_dragged_as_a_whole() {
        // Two cards that follow each other on different columns make a row.
        let (mut t, pair) = (0..50)
            .find_map(|seed| {
                let t = GenericTable::new("all-in-a-row-ii", seed).unwrap();
                let columns = t.game.spec().zones_of(ZoneRole::Tableau);
                let next = |a: ZoneId, b: ZoneId| {
                    let rank = |zone| t.game.zone(zone).last().unwrap().card.rank as u8;
                    rank(b) == rank(a) + 1
                };
                let pairs = columns
                    .iter()
                    .flat_map(|&a| columns.iter().map(move |&b| (a, b)));
                let pair = pairs.into_iter().find(|&(a, b)| next(a, b));
                pair.map(|pair| (t, pair))
            })
            .unwrap();
        let row = t.game.spec().first_of(ZoneRole::Reserve).unwrap();
        let home = t.game.spec().first_of(ZoneRole::Foundation).unwrap();
        for from in [pair.0, pair.1] {
            t.transfer(
                Spot {
                    zone: from,
                    index: 3,
                },
                Spot {
                    zone: row,
                    index: 0,
                },
            );
        }
        assert_eq!(t.game.zone(row).len(), 2);
        let top = Spot {
            zone: row,
            index: 1,
        };
        assert_eq!(t.lift(top), Some((row, 0)));
        t.transfer(
            top,
            Spot {
                zone: home,
                index: 0,
            },
        );
        assert_eq!(t.game.zone(home).len(), 2);
    }

    #[test]
    fn pointer_quick_move_rejects_covered_and_disabled_then_undoes_one_card() {
        let mut t = table(5);
        let ace = column(&t, 2, 2);
        let stale = column(&t, 1, 1);
        t.selected = Some(stale);
        assert!(!t.quick_move_at(t.focus, true, true));
        assert!(!t.quick_move_at(column(&t, 2, 1), true, true));
        assert!(!t.quick_move_at(ace, false, false));
        assert_eq!(t.selected, Some(stale));
        assert!(t.quick_move_at(ace, true, true));
        assert_eq!(t.game.move_count(), 1);
        assert!(t.selected.is_none());
        assert_eq!((0..4).map(|i| foundation_len(&t, i)).sum::<usize>(), 1);
        t.undo();
        assert_eq!(t.game.move_count(), 0);
        assert_eq!(t.game.zone(ace.zone).len(), 3);
    }

    #[test]
    fn pointer_quick_move_run_uses_first_legal_column() {
        for seed in 0..100 {
            let mut t = table(seed);
            let zones = t.game.spec().zones_of(ZoneRole::Tableau);
            for &from in &zones {
                for &to in &zones {
                    let first = Action::Move { from, to, count: 1 };
                    if !t.game.can_apply(first) {
                        continue;
                    }
                    t.execute(first).unwrap();
                    let spot = Spot {
                        zone: to,
                        index: t.game.zone(to).len() - 2,
                    };
                    if let Some(&target) = zones.iter().find(|&&z| {
                        t.game.can_apply(Action::Move {
                            from: to,
                            to: z,
                            count: 2,
                        })
                    }) {
                        let n = t.game.zone(target).len();
                        assert!(!t.quick_move_at(spot, true, false));
                        assert!(t.quick_move_at(spot, true, true));
                        assert_eq!(t.game.zone(target).len(), n + 2);
                        t.undo();
                        assert_eq!(t.game.zone(to).len(), spot.index + 2);
                        return;
                    }
                    t.undo();
                }
            }
        }
        panic!("no run found");
    }

    #[test]
    fn opt_in_undo_and_quick_move() {
        let mut t = table(5);
        t.tick_autoplay();
        t.quick_move(); // Stock focus is never a foundation transfer.
        assert_eq!(t.game.move_count(), 0);
        t.toggle_autoplay();
        t.tick_autoplay(); // Nothing can ever lie on the exposed heart ace.
        assert_eq!(t.game.move_count(), 1);
        assert_eq!(foundation_len(&t, 2), 1);
        // No further safe move: Auto keeps waiting instead of switching itself off.
        while assist::safe_foundation_action(&t.game).is_some() {
            t.tick_autoplay();
        }
        let moves = t.game.move_count();
        t.tick_autoplay();
        assert_eq!(t.game.move_count(), moves);
        assert!(t.autoplay_enabled() && t.autoplay);
        for left in (0..moves).rev() {
            t.undo();
            t.tick_autoplay();
            assert_eq!(t.game.move_count(), left);
            assert!(!t.autoplay, "Undo pauses Auto");
        }
        t.activate(column(&t, 2, 2)); // seed 5: exposed heart ace
        t.change_pile(1);
        t.quick_move();
        assert_eq!(foundation_len(&t, 2), 1); // hearts
        assert!(t.selected.is_none());
    }

    #[test]
    fn a_dialog_or_menu_command_retires_the_last_draw() {
        let mut t = table(42);
        t.draw();
        assert!(t.announcement().starts_with("Drew "));
        t.clear_feedback();
        assert_eq!(t.announcement(), "Stock, 23 cards");
        t.draw();
        assert!(t.announcement().starts_with("Drew "));
        t.toggle_autoplay();
        assert!(t.message.starts_with("Safe autoplay "));
        assert_eq!(t.announcement(), "Stock, 22 cards");
    }

    #[test]
    fn announcement_follows_focus_and_moves_without_repeating() {
        let mut t = table(5);
        t.focus = column(&t, 2, 2);
        assert_eq!(t.announcement(), "Ace of hearts, column 3, face up");
        // A redraw (same state) gives the same text.
        assert_eq!(t.announcement(), t.announcement());
        t.change_pile(1);
        assert_eq!(t.announcement(), "Two of hearts, column 4, face up");
        // Picking up a card says so.
        t.activate(column(&t, 2, 2));
        assert_eq!(
            t.announcement(),
            "Ace of hearts, column 3, face up, selected"
        );
        t.cancel();
        // A move is announced once, with where focus lands, and not again after focus moves.
        t.activate(column(&t, 2, 2));
        let foundation = t.game.spec().zones_of(ZoneRole::Foundation)[2];
        t.activate(Spot {
            zone: foundation,
            index: 0,
        });
        let said = t.announcement();
        assert!(
            said.starts_with("Moved Ace of hearts to hearts foundation"),
            "{said}"
        );
        assert!(said.contains("Turned up"), "{said}");
        t.change_pile(1);
        assert!(!t.announcement().starts_with("Moved"));
        t.change_pile(-1);
        assert_eq!(t.focus.zone, foundation);
        assert!(!t.announcement().starts_with("Moved"));
    }

    #[test]
    fn announcement_never_reuses_a_sentence_across_undo_and_holds_say_where_focus_is() {
        let mut t = table(5);
        let ace = column(&t, 2, 2);
        let foundation = t.game.spec().zones_of(ZoneRole::Foundation)[2];
        t.activate(ace);
        t.activate(Spot {
            zone: foundation,
            index: 0,
        });
        let first = t.announcement();
        assert!(first.starts_with("Moved Ace of hearts"), "{first}");
        t.undo();
        // A different move at the same move count and focus is described afresh.
        t.activate(column(&t, 1, 1)); // Three of diamonds
        t.change_pile(0);
        let held = t.announcement();
        assert!(held.contains("selected"), "{held}");
        // Carrying a card, moving focus says where focus is and what is held.
        t.change_pile(1);
        let carried = t.announcement();
        assert!(
            carried.ends_with(", holding Three of diamonds"),
            "{carried}"
        );
        assert_ne!(carried, held);
        // Picking up a different card in the same pile is announced too.
        t.cancel();
        t.activate(column(&t, 4, 4));
        let queen = t.announcement();
        assert!(queen.starts_with("Queen of diamonds"), "{queen}");
        assert_ne!(queen, first);
    }

    fn double_klondike(seed: u64) -> GenericTable {
        GenericTable::new(solgame_core::engine::double_klondike::DOUBLE_KLONDIKE, seed).unwrap()
    }

    /// Run the scheduler for `ticks` frames, 0.3 s apart, starting at `*now`.
    fn run_ticks(t: &mut GenericTable, now: &mut f64, ticks: usize) {
        for _ in 0..ticks {
            *now += 0.3;
            t.advance_autoplay(*now, false);
        }
    }

    #[test]
    fn auto_without_a_proven_move_waits_in_a_stable_on_state() {
        let mut t = double_klondike(5);
        let mut now = 1.;
        t.toggle_autoplay();
        let moves = t.game.move_count();
        assert!(t.autoplay_pending());
        for _ in 0..5 {
            run_ticks(&mut t, &mut now, 3);
            // Never flips to Paused and never turns the preference off.
            assert!(t.autoplay_enabled() && t.autoplay);
            assert_eq!(t.game.move_count(), moves);
            assert!(!t.autoplay_pending(), "stalled On is a quiet board");
        }
        assert_eq!(t.message, "No proven safe automatic move.");
        // The board is not judged again until it changes.
        t.message = "";
        run_ticks(&mut t, &mut now, 3);
        assert_eq!(t.message, "");
        // A temporary input block neither pauses nor speeds up Auto.
        t.advance_autoplay(now + 0.3, true);
        assert!(t.autoplay_enabled() && t.autoplay);
        // The same deal later gets a fresh evaluation after a new toggle cycle.
        t.toggle_autoplay();
        assert!(!t.autoplay_enabled() && !t.autoplay);
        t.toggle_autoplay();
        assert!(t.autoplay_enabled() && t.autoplay);
        t.message = "";
        run_ticks(&mut t, &mut now, 3);
        assert_eq!(t.message, "No proven safe automatic move.");
        assert!(!t.autoplay_pending());
        // A legal new draw wakes an On-but-stalled Auto without changing the
        // preference. It can re-evaluate the new position and animate if safe.
        t.execute(Action::Draw).unwrap();
        assert!(t.autoplay_enabled() && t.autoplay && t.autoplay_pending());
    }

    #[test]
    fn manual_input_pauses_auto_only_while_it_lasts_and_undo_pauses_it() {
        let mut t = double_klondike(5);
        let mut now = 1.;
        t.toggle_autoplay();
        run_ticks(&mut t, &mut now, 2);
        // Play a legal single-card move by hand.
        let source = (0..t.game.spec().zones.len())
            .map(|z| ZoneId(z as u16))
            .find(|&z| {
                t.game
                    .legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::Move { from, count: 1, .. } if *from == z))
            })
            .unwrap();
        let Action::Move { to, .. } = t
            .game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Move { from, count: 1, .. } if *from == source))
            .unwrap()
        else {
            unreachable!()
        };
        let top = t.game.zone(source).len() - 1;
        t.transfer(
            Spot {
                zone: source,
                index: top,
            },
            Spot { zone: to, index: 0 },
        );
        assert_eq!(t.game.move_count(), 1);
        assert!(!t.autoplay);
        // Once the gesture is over, Auto takes over again on its own.
        run_ticks(&mut t, &mut now, 1);
        assert!(t.autoplay_enabled() && t.autoplay);
        // Picking a card up and cancelling it also leaves Auto running afterwards.
        let spot = Spot {
            zone: source,
            index: 0,
        };
        t.selected = Some(spot);
        t.stop_autoplay();
        run_ticks(&mut t, &mut now, 2);
        assert!(!t.autoplay, "a picked-up card blocks Auto");
        t.cancel();
        run_ticks(&mut t, &mut now, 1);
        assert!(t.autoplay_enabled() && t.autoplay);
        // Undo is an explicit pause: it stays paused however the board changes.
        t.undo();
        run_ticks(&mut t, &mut now, 4);
        assert!(t.autoplay_enabled() && !t.autoplay);
    }

    #[test]
    fn drag_transfers_like_two_clicks_and_refusals_drop_the_pick() {
        let mut t = table(5);
        let ace = column(&t, 2, 2); // seed 5: exposed heart ace
        assert_eq!(t.lift(ace), Some((ace.zone, 2)));
        assert_eq!(t.lift(column(&t, 2, 0)), None); // face down
        t.transfer(ace, column(&t, 0, 0));
        assert_eq!(t.game.move_count(), 0);
        let stock = Spot {
            zone: t.game.spec().first_of(ZoneRole::Stock).unwrap(),
            index: 0,
        };
        t.transfer(ace, stock);
        t.transfer(stock, column(&t, 0, 0));
        assert_eq!(t.game.move_count(), 0);
        assert!(t.selected.is_none());
        let hearts = Spot {
            zone: t.game.spec().zones_of(ZoneRole::Foundation)[2],
            index: 0,
        };
        t.transfer(ace, hearts);
        assert_eq!(foundation_len(&t, 2), 1);
        assert!(t.selected.is_none());
    }

    #[test]
    fn traverses_all_piles_both_ways() {
        let mut t = table(10);
        let mut seen = [false; 13];
        for _ in 0..13 {
            seen[t.ordinal(t.focus)] = true;
            t.change_pile(1);
        }
        assert!(seen.into_iter().all(|v| v));
        assert_eq!(t.ordinal(t.focus), 0);
        t.change_pile(-1);
        assert_eq!(t.ordinal(t.focus), 12);
    }

    #[test]
    fn rainfall_draws_a_partial_final_row_and_restores_it() -> io::Result<()> {
        let mut table = GenericTable::new("rainfall", 33)?;
        for _ in 0..4 {
            table.draw();
        }
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        assert_eq!(table.game.zone(columns[1]).len(), 6);
        assert_eq!(table.game.zone(columns[2]).len(), 5);
        let path = std::env::temp_dir().join(format!("rainfall-{}", std::process::id()));
        let mut resumed = GenericTable::from_save(table.save()?, &History::new(path))?;
        assert_eq!(resumed.game.view(), table.game.view());
        resumed.undo();
        assert_eq!(resumed.game.zone(columns[1]).len(), 5);
        Ok(())
    }

    #[test]
    fn keyboard_stock_undo_and_cancel() {
        let mut t = table(10);
        t.activate(t.focus);
        let waste = t.game.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(t.game.zone(waste).len(), 1);
        t.change_pile(1);
        t.activate(t.focus);
        assert_eq!(t.selected.map(|s| s.zone), Some(waste));
        t.undo();
        assert_eq!(t.selected, None);
        assert!(t.game.zone(waste).is_empty());
    }

    #[test]
    fn transfer_uses_engine_then_undo_restores_board() {
        for seed in 0..100 {
            let mut t = table(seed);
            for src in 0..7 {
                let i = t.game.zone(column(&t, src, 0).zone).len() - 1;
                for dst in 0..7 {
                    let (from, to) = (column(&t, src, i), column(&t, dst, 0));
                    let action = Action::Move {
                        from: from.zone,
                        count: 1,
                        to: to.zone,
                    };
                    if !t.game.can_apply(action) {
                        continue;
                    }
                    let card = t.game.zone(from.zone)[i].card;
                    t.activate(from);
                    t.activate(to);
                    assert_eq!(t.selected, None);
                    assert_eq!(t.game.zone(to.zone).last().unwrap().card, card);
                    t.undo();
                    assert_eq!(t.game.zone(from.zone)[i].card, card);
                    return;
                }
            }
        }
        panic!("no move on any test deal");
    }

    #[test]
    fn fresh_replayed_and_new_deals_keep_the_injected_clock() -> io::Result<()> {
        use crate::clock::ManualClock;
        use std::time::Duration;

        let clock = Arc::new(ManualClock::default());
        let ordinary = GenericTable::new_with_clock("easthaven", 12, clock.clone())?;
        let vegas = GenericTable::classic_with_clock(
            DrawProfile::Three,
            12,
            ScoringMode::Vegas,
            clock.clone(),
        )?;
        for initial in [ordinary, vegas] {
            let mode = initial.scoring_mode();
            let replay = initial.deal_again(12, DrawProfile::Three, mode)?;
            let new_deal = replay.deal_again(99, DrawProfile::Three, mode)?;
            assert_eq!(initial.game, replay.game);
            assert_ne!(initial.attempt.id(), replay.attempt.id());
            for mut table in [initial, replay, new_deal] {
                assert_eq!(table.save()?.elapsed_ms, 0);
                table.draw();
                assert!(table.game.move_count() > 0);
                table.set_clock_paused(false);
                clock.advance(Duration::from_millis(297));
                assert_eq!(table.save()?.elapsed_ms, 297);
            }
        }
        Ok(())
    }

    #[test]
    fn draw_three_save_round_trips_board_undo_time_and_attempt_id() -> io::Result<()> {
        let mut t = GenericTable::new(KLONDIKE_DRAW3, 42)?;
        t.draw();
        t.draw();
        t.undo();
        let save = t.save()?;
        assert_eq!(save.actions, vec![Action::Draw]);
        let bytes = save.encode().map_err(|e| other(&e.to_string()))?;
        let dir =
            std::env::temp_dir().join(format!("solgame-generic-table-{}", std::process::id()));
        let history = History::new(dir.clone());
        let decoded = SaveGame::decode(&bytes).map_err(|e| other(&e.to_string()))?;
        let clock = Arc::new(crate::clock::ManualClock::default());
        let mut resumed = GenericTable::from_save_with_clock(decoded, &history, clock.clone())?;
        assert_eq!(resumed.game, t.game);
        assert_eq!(resumed.save()?.attempt, save.attempt);
        assert_eq!(resumed.save()?, save);
        clock.advance(std::time::Duration::from_millis(317));
        assert_eq!(resumed.save()?.elapsed_ms, save.elapsed_ms + 317);
        resumed.undo();
        assert_eq!(resumed.game, GenericTable::new(KLONDIKE_DRAW3, 42)?.game);
        assert!(resumed.save()?.actions.is_empty());
        assert_ne!(
            GenericTable::new(KLONDIKE_DRAW3, 42)?.save()?.attempt,
            save.attempt
        );
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }

    /// What the next foundation may take depends on every card of this one.
    #[test]
    fn the_keys_reach_every_card_of_a_fanned_foundation() -> io::Result<()> {
        let mut table = GenericTable::new("osmosis", 1)?;
        let home = table.game.spec().zones_of(ZoneRole::Foundation)[0];
        for _ in 0..400 {
            if table.game.zone(home).len() >= 3 {
                break;
            }
            let to_home = assist::safe_foundation_action(&table.game)
                .or_else(|| table.stock_action())
                .expect("a way on");
            assert!(table.apply(to_home));
        }
        let last = table.game.zone(home).len() - 1;
        assert!(last >= 2);
        table.focus = table.at(table.ordinal(Spot {
            zone: home,
            index: 0,
        }));
        assert_eq!(table.focus.index, last);
        let top = table.announcement();
        table.change_depth(-1);
        assert_eq!(table.focus.index, last - 1);
        assert_ne!(table.announcement(), top);
        table.change_depth(1);
        assert_eq!(table.focus.index, last);
        Ok(())
    }

    #[test]
    fn forty_thieves_selects_duplicate_aces_by_zone_and_roundtrips_history() -> io::Result<()> {
        let mut table = GenericTable::new("forty-thieves", 33)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        let foundations = table.game.spec().zones_of(ZoneRole::Foundation);
        let first = *table.game.zone(columns[0]).last().unwrap();
        let other = *table.game.zone(columns[6]).last().unwrap();
        assert_eq!(first.card, other.card);
        assert_ne!(first.instance, other.instance);
        table.change_pile(10);
        assert_eq!(table.focus.zone, columns[0]);
        table.activate(table.focus);
        assert_eq!(table.selected, Some(table.focus));
        table.change_pile(-8);
        table.activate(table.focus);
        assert_eq!(table.game.zone(foundations[0]), &[first]);
        let second = Spot {
            zone: columns[6],
            index: 3,
        };
        table.activate(second);
        table.activate(Spot {
            zone: foundations[7],
            index: 0,
        });
        assert_eq!(table.game.zone(foundations[7]), &[other]);
        table.undo();
        assert!(table.game.zone(foundations[7]).is_empty());
        table.redo();
        assert_eq!(table.game.zone(foundations[7]), &[other]);
        table.draw();
        assert_eq!(table.game.move_count(), 3);
        assert_eq!(table.observe_win(), None);
        let save = table.save()?;
        let temp =
            std::env::temp_dir().join(format!("solgame-forty-generic-{}", std::process::id()));
        let mut restored = GenericTable::from_save(save.clone(), &History::new(temp))?;
        assert_eq!(restored.game.view(), table.game.view());
        assert_eq!(
            restored.variant(),
            SpecGame::from_game_id("forty-thieves").unwrap()
        );
        assert_eq!(restored.save()?.attempt, save.attempt);
        restored.undo();
        assert_eq!(restored.game.move_count(), 2);
        assert_eq!(restored.observe_win(), None);
        Ok(())
    }

    #[test]
    fn other_families_work_through_the_same_controller() {
        use solgame_core::engine::{freecell::FREECELL, klondike::EASTHAVEN};
        let mut free = GenericTable::new(FREECELL, 3).unwrap();
        assert!(!free.has_stock());
        // Safe-home games start on the first column, not on an empty cell.
        assert_eq!(free.role(free.focus.zone), ZoneRole::Tableau);
        free.change_pile(1);
        let mut east = GenericTable::new(EASTHAVEN, 3).unwrap();
        east.draw();
        assert_eq!(east.message, "Stock row dealt.");
        assert_eq!(east.game.move_count(), 1);
    }

    #[test]
    fn spec_only_games_play_save_and_resume_through_the_table() -> io::Result<()> {
        let history = History::new(
            std::env::temp_dir().join(format!("solgame-spec-only-{}", std::process::id())),
        );
        for id in ["canfield", "accordion", "clock", "tripeaks-non-wrapping"] {
            let mut table = GenericTable::new(id, 12)?;
            // Play a few legal moves through the press-and-place controls.
            for _ in 0..6 {
                let Some(action) = table.game.legal_actions().into_iter().next() else {
                    break;
                };
                match action {
                    Action::Move { from, to, .. } => {
                        let top = table.game.zone(from).len().saturating_sub(1);
                        table.activate(Spot {
                            zone: from,
                            index: top,
                        });
                        if table.game.spec().clock.is_none() {
                            table.activate(Spot { zone: to, index: 0 });
                        }
                    }
                    Action::Draw | Action::DealRow | Action::Fill | Action::Redeal => table.draw(),
                    _ => break,
                }
            }
            assert!(table.game.move_count() > 0, "{id}");
            let restored = GenericTable::from_save(table.save()?, &history)?;
            assert_eq!(restored.game.view(), table.game.view(), "{id}");
        }
        Ok(())
    }

    #[test]
    fn clock_keeps_focus_on_the_one_card_that_can_be_turned() {
        let mut table = GenericTable::new("clock", 4).unwrap();
        let playable = |table: &GenericTable| {
            let zone = table.game.clock_active().unwrap();
            let index = table.game.zone(zone).len() - 1;
            assert_eq!(table.focus, Spot { zone, index });
        };
        playable(&table);
        for _ in 0..10 {
            table.activate(table.focus);
            playable(&table);
        }
        table.undo();
        playable(&table);
        table.redo();
        playable(&table);
        // Another pile can still be read, and the next turn comes back.
        table.change_pile(1);
        table.activate(table.focus);
        playable(&table);
        assert!(GenericTable::new("accordion", 4)
            .unwrap()
            .game
            .clock_active()
            .is_none());
    }

    #[test]
    fn clock_plays_its_forced_moves_from_any_press_to_the_end() {
        let mut table = GenericTable::new("clock", 4).unwrap();
        for _ in 0..60 {
            table.activate(table.focus);
        }
        assert_ne!(table.game.outcome(), solgame_core::engine::Outcome::Playing);
        assert_eq!(table.message, "No move left.");
    }
}
