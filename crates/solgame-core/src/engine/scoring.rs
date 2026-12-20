//! Scoring as a separate, event-driven layer (see `docs/architecture.md`, Risks).
//!
//! Rules never consult the score. A [`Scorer`] watches the [`Event`]s an
//! applied action produced and keeps one score delta per applied action, so it
//! follows the game's undo and redo exactly.
//!
//! Two kinds of score exist:
//! * **Klondike modes** ([`ScoringMode::Standard`], [`ScoringMode::Vegas`],
//!   [`ScoringMode::VegasCumulative`]) for games whose [`ScoreScheme`] is
//!   [`ScoreScheme::Klondike`].
//! * **Natural scores** that are part of the game itself ([`ScoreScheme::Golf`],
//!   [`ScoreScheme::Spider`], [`ScoreScheme::Pyramid`]). They are computed from
//!   the table and the move count and ignore the chosen mode except `None`.

use super::spec::{GameSpec, Redeals, ZoneRole};
use super::{Event, View};

/// Which score a game keeps. Lives with the game's catalog metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreScheme {
    /// No score is shown.
    None,
    /// Windows-style Standard and Vegas scoring.
    Klondike,
    /// Cards left on the table; lower is better.
    Golf,
    /// 500, minus one per move, plus 100 per completed run.
    Spider,
    /// Five points per card cleared from the pyramid (waste cards don't count).
    Pyramid,
}

impl ScoreScheme {
    /// Whether the player can choose a [`ScoringMode`] for this game.
    pub const fn has_modes(self) -> bool {
        matches!(self, Self::Klondike)
    }

    /// Whether a lower score is the better one (for "best score" records).
    pub const fn lower_is_better(self) -> bool {
        matches!(self, Self::Golf)
    }
}

/// The player's scoring choice. Applies to games with [`ScoreScheme::Klondike`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScoringMode {
    None,
    #[default]
    Standard,
    Vegas,
    /// Vegas, with a bankroll carried across deals.
    VegasCumulative,
}

impl ScoringMode {
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::Standard,
        Self::Vegas,
        Self::VegasCumulative,
    ];

    pub const fn is_vegas(self) -> bool {
        matches!(self, Self::Vegas | Self::VegasCumulative)
    }

    /// Stable key for settings files.
    pub const fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Standard => "standard",
            Self::Vegas => "vegas",
            Self::VegasCumulative => "vegas-cumulative",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.key() == key)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Standard => "Standard",
            Self::Vegas => "Vegas",
            Self::VegasCumulative => "Vegas cumulative",
        }
    }

    /// The redeal limit this mode imposes on a stock that turns `draw` cards:
    /// Vegas allows one pass through a draw-one stock and three through a
    /// draw-three stock. `None` keeps the game's own policy.
    pub const fn redeal_limit(self, draw: u8) -> Option<Redeals> {
        if !self.is_vegas() {
            return None;
        }
        Some(if draw >= 3 {
            Redeals::Limited(2)
        } else {
            Redeals::Limited(0)
        })
    }

    /// `spec` with this mode's stock limits. Rules stay in the spec, not the UI.
    /// The game ID is kept: callers must record the mode alongside the deal.
    pub fn restrict(self, spec: &GameSpec) -> GameSpec {
        let mut spec = spec.clone();
        if let Some(stock) = spec.stock.as_mut() {
            if let Some(limit) = self.redeal_limit(stock.draw) {
                stock.redeals = tighter(stock.redeals, limit);
            }
        }
        spec
    }
}

fn tighter(current: Redeals, limit: Redeals) -> Redeals {
    match (current, limit) {
        (Redeals::Limited(a), Redeals::Limited(b)) => Redeals::Limited(a.min(b)),
        (Redeals::Unlimited, limit) => limit,
        (current, Redeals::Unlimited) => current,
    }
}

/// Standard scoring points (Windows Solitaire values).
pub mod standard {
    pub const WASTE_TO_TABLEAU: i32 = 5;
    pub const TO_FOUNDATION: i32 = 10;
    pub const TURN_OVER: i32 = 5;
    pub const FOUNDATION_TO_TABLEAU: i32 = -15;
    pub const RECYCLE_DRAW_ONE: i32 = -100;
    /// Charged from the third recycle on, i.e. after three passes.
    pub const RECYCLE_DRAW_THREE: i32 = -20;
    pub const FREE_DRAW_THREE_RECYCLES: usize = 2;
    /// Two points lost every ten seconds of play.
    pub const TIME_PENALTY: i32 = -2;
    pub const TIME_PENALTY_EVERY_SECS: u64 = 10;
    /// Win bonus is this divided by elapsed seconds, for games over 30 seconds.
    pub const WIN_BONUS_NUMERATOR: u64 = 700_000;
    pub const WIN_BONUS_MIN_SECS: u64 = 30;
}

/// Vegas scoring points.
pub mod vegas {
    pub const ANTE: i32 = -52;
    pub const PER_FOUNDATION_CARD: i32 = 5;
}

/// Tracks one deal's score. Call [`Scorer::record`] after every successful
/// `apply`, and [`Scorer::undo`] / [`Scorer::redo`] alongside the game's.
#[derive(Debug, Clone)]
pub struct Scorer {
    scheme: ScoreScheme,
    mode: ScoringMode,
    roles: Vec<ZoneRole>,
    draw: u8,
    /// Score at deal start: 0, or the Vegas ante (plus bankroll if cumulative).
    base: i32,
    /// One delta per applied action, oldest first.
    past: Vec<i32>,
    future: Vec<i32>,
    /// Waste recycles per applied action, parallel to `past`.
    recycles: Vec<u8>,
    future_recycles: Vec<u8>,
}

impl Scorer {
    /// A scorer for a new deal of `spec`. `bankroll` is the cumulative Vegas
    /// balance before this deal; other modes ignore it.
    pub fn new(spec: &GameSpec, scheme: ScoreScheme, mode: ScoringMode, bankroll: i32) -> Self {
        let mode = if scheme.has_modes() || mode == ScoringMode::None {
            mode
        } else {
            ScoringMode::Standard
        };
        let base = match (scheme, mode) {
            (ScoreScheme::Klondike, ScoringMode::Vegas) => vegas::ANTE,
            (ScoreScheme::Klondike, ScoringMode::VegasCumulative) => bankroll + vegas::ANTE,
            _ => 0,
        };
        Self {
            scheme,
            mode,
            roles: spec.zones.iter().map(|zone| zone.role).collect(),
            draw: spec.stock.map_or(1, |stock| stock.draw),
            base,
            past: Vec::new(),
            future: Vec::new(),
            recycles: Vec::new(),
            future_recycles: Vec::new(),
        }
    }

    pub const fn scheme(&self) -> ScoreScheme {
        self.scheme
    }

    pub const fn mode(&self) -> ScoringMode {
        self.mode
    }

    /// Whether a score should be shown at all.
    pub const fn is_active(&self) -> bool {
        !matches!(self.scheme, ScoreScheme::None) && !matches!(self.mode, ScoringMode::None)
    }

    /// Record the events of one successful action. Clears the redo stack.
    pub fn record(&mut self, events: &[Event]) {
        let mut recycled: usize = self.recycles.iter().map(|&n| usize::from(n)).sum();
        let mut delta = 0;
        let mut here = 0u8;
        for event in events {
            if self.scheme == ScoreScheme::Klondike {
                delta += self.points(*event, recycled);
            }
            if *event == Event::StockRecycled {
                recycled += 1;
                here = here.saturating_add(1);
            }
        }
        self.past.push(delta);
        self.recycles.push(here);
        self.future.clear();
        self.future_recycles.clear();
    }

    pub fn undo(&mut self) {
        if let (Some(delta), Some(n)) = (self.past.pop(), self.recycles.pop()) {
            self.future.push(delta);
            self.future_recycles.push(n);
        }
    }

    pub fn redo(&mut self) {
        if let (Some(delta), Some(n)) = (self.future.pop(), self.future_recycles.pop()) {
            self.past.push(delta);
            self.recycles.push(n);
        }
    }

    /// Number of recorded actions; should equal the game's `move_count`.
    pub fn len(&self) -> usize {
        self.past.len()
    }

    pub fn is_empty(&self) -> bool {
        self.past.is_empty()
    }

    /// Score from moves alone, without time adjustments. `None` when inactive.
    /// Natural schemes read the table from `view`.
    pub fn score(&self, view: &View<'_>) -> Option<i32> {
        if !self.is_active() {
            return None;
        }
        let moves = self.past.len() as i32;
        let count = |role: ZoneRole| -> i32 {
            view.zones
                .iter()
                .filter(|zone| zone.role == role)
                .map(|zone| zone.cards.len() as i32)
                .sum()
        };
        Some(match self.scheme {
            ScoreScheme::None => return None,
            ScoreScheme::Klondike => self.klondike_score(),
            ScoreScheme::Golf => count(ZoneRole::Tableau),
            ScoreScheme::Spider => 500 - moves + 100 * (count(ZoneRole::Foundation) / 13),
            ScoreScheme::Pyramid => {
                let cells = view
                    .zones
                    .iter()
                    .filter(|zone| zone.role == ZoneRole::Pyramid)
                    .count() as i32;
                5 * (cells - count(ZoneRole::Pyramid))
            }
        })
    }

    /// Score including Standard mode's time penalty and win bonus.
    pub fn final_score(&self, view: &View<'_>, elapsed_secs: u64, won: bool) -> Option<i32> {
        let score = self.score(view)?;
        if !(self.scheme == ScoreScheme::Klondike && self.mode == ScoringMode::Standard) {
            return Some(score);
        }
        let penalty =
            (elapsed_secs / standard::TIME_PENALTY_EVERY_SECS) as i32 * standard::TIME_PENALTY;
        let bonus = if won && elapsed_secs >= standard::WIN_BONUS_MIN_SECS {
            (standard::WIN_BONUS_NUMERATOR / elapsed_secs) as i32
        } else {
            0
        };
        Some((score + penalty).max(0) + bonus)
    }

    /// The cumulative Vegas bankroll after this deal, to persist. Other modes
    /// return `bankroll` unchanged.
    pub fn bankroll_after(&self, bankroll: i32) -> i32 {
        match (self.scheme, self.mode) {
            (ScoreScheme::Klondike, ScoringMode::VegasCumulative) => self.klondike_score(),
            _ => bankroll,
        }
    }

    fn klondike_score(&self) -> i32 {
        if self.mode == ScoringMode::Standard {
            // Standard never drops below zero, step by step.
            self.past
                .iter()
                .fold(self.base, |score, delta| (score + delta).max(0))
        } else {
            self.base + self.past.iter().sum::<i32>()
        }
    }

    fn role(&self, zone: super::ZoneId) -> Option<ZoneRole> {
        self.roles.get(zone.index()).copied()
    }

    /// Points for one event; `recycled` is the number of earlier recycles this deal.
    fn points(&self, event: Event, recycled: usize) -> i32 {
        use ZoneRole::{Foundation, Stock, Tableau, Waste};
        match (self.mode, event) {
            (ScoringMode::Standard, Event::CardsMoved { from, to, count }) => {
                match (self.role(from), self.role(to)) {
                    (Some(Waste), Some(Tableau)) => standard::WASTE_TO_TABLEAU,
                    (Some(Foundation), Some(Foundation)) => 0,
                    (Some(Foundation), _) => standard::FOUNDATION_TO_TABLEAU,
                    (Some(Stock), _) => 0,
                    (_, Some(Foundation)) => standard::TO_FOUNDATION * i32::from(count),
                    _ => 0,
                }
            }
            (
                ScoringMode::Standard,
                Event::CardFlipped {
                    zone,
                    face_up: true,
                    ..
                },
            ) if self.role(zone) == Some(Tableau) => standard::TURN_OVER,
            (ScoringMode::Standard, Event::StockRecycled) => {
                if self.draw >= 3 {
                    if recycled < standard::FREE_DRAW_THREE_RECYCLES {
                        0
                    } else {
                        standard::RECYCLE_DRAW_THREE
                    }
                } else {
                    standard::RECYCLE_DRAW_ONE
                }
            }
            (mode, Event::CardsMoved { from, to, count }) if mode.is_vegas() => {
                let n = i32::from(count) * vegas::PER_FOUNDATION_CARD;
                match (self.role(from), self.role(to)) {
                    (Some(Foundation), Some(Foundation)) => 0,
                    (_, Some(Foundation)) => n,
                    (Some(Foundation), _) => -n,
                    _ => 0,
                }
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{registry, Action, Game as _, RuleGame};
    use std::sync::Arc;

    fn find(game: &RuleGame, from: ZoneRole, to: ZoneRole) -> Option<Action> {
        let view = game.view();
        let role = |z: super::super::ZoneId| view.zones[z.index()].role;
        game.legal_actions()
            .into_iter()
            .find(|action| match *action {
                Action::Move { from: f, to: t, .. } => role(f) == from && role(t) == to,
                _ => false,
            })
    }

    fn play(game: &mut RuleGame, scorer: &mut Scorer, action: Action) {
        let events = game.apply(action).expect("legal");
        scorer.record(&events);
    }

    fn klondike(mode: ScoringMode, seed: u64, bankroll: i32) -> (RuleGame, Scorer) {
        let entry = registry::lookup_str("klondike-draw1").unwrap();
        let spec = mode.restrict(entry.spec());
        let game = RuleGame::new(Arc::new(spec.clone()), seed).unwrap();
        let scorer = Scorer::new(&spec, ScoreScheme::Klondike, mode, bankroll);
        (game, scorer)
    }

    /// Plays greedily: foundation moves, then waste to tableau, then draw.
    fn greedy(game: &mut RuleGame, scorer: &mut Scorer, steps: usize) {
        use ZoneRole::*;
        for _ in 0..steps {
            let action = find(game, Tableau, Foundation)
                .or_else(|| find(game, Waste, Foundation))
                .or_else(|| find(game, Waste, Tableau))
                .or_else(|| game.can_apply(Action::Draw).then_some(Action::Draw));
            match action {
                Some(action) => play(game, scorer, action),
                None => break,
            }
        }
    }

    #[test]
    fn standard_points_follow_events() {
        let spec = registry::lookup_str("klondike-draw1").unwrap().spec();
        let mut scorer = Scorer::new(spec, ScoreScheme::Klondike, ScoringMode::Standard, 0);
        let zone = |role| {
            super::super::ZoneId(spec.zones.iter().position(|z| z.role == role).unwrap() as u16)
        };
        let (stock, waste, tableau, foundation) = (
            zone(ZoneRole::Stock),
            zone(ZoneRole::Waste),
            zone(ZoneRole::Tableau),
            zone(ZoneRole::Foundation),
        );
        let view = RuleGame::new(Arc::new(spec.clone()), 1).unwrap();
        let score = |s: &Scorer| s.score(&view.view()).unwrap();

        scorer.record(&[Event::CardsMoved {
            from: stock,
            to: waste,
            count: 1,
        }]);
        assert_eq!(score(&scorer), 0);
        scorer.record(&[Event::CardsMoved {
            from: waste,
            to: tableau,
            count: 1,
        }]);
        assert_eq!(score(&scorer), 5);
        scorer.record(&[
            Event::CardsMoved {
                from: tableau,
                to: foundation,
                count: 1,
            },
            Event::CardFlipped {
                zone: tableau,
                index: 0,
                face_up: true,
            },
        ]);
        assert_eq!(score(&scorer), 20);
        scorer.record(&[Event::CardsMoved {
            from: foundation,
            to: tableau,
            count: 1,
        }]);
        assert_eq!(score(&scorer), 5);
        scorer.record(&[Event::StockRecycled]);
        assert_eq!(score(&scorer), 0, "Standard never goes below zero");
        scorer.undo();
        assert_eq!(score(&scorer), 5);
        scorer.redo();
        assert_eq!(score(&scorer), 0);
        assert_eq!(scorer.len(), 5);
    }

    #[test]
    fn draw_three_recycles_are_free_for_three_passes() {
        let spec = registry::lookup_str("klondike-draw3").unwrap().spec();
        let game = RuleGame::new(Arc::new(spec.clone()), 1).unwrap();
        let mut scorer = Scorer::new(spec, ScoreScheme::Klondike, ScoringMode::Standard, 0);
        let tableau = spec
            .zones
            .iter()
            .position(|z| z.role == ZoneRole::Tableau)
            .unwrap();
        let foundation = spec
            .zones
            .iter()
            .position(|z| z.role == ZoneRole::Foundation)
            .unwrap();
        for _ in 0..10 {
            scorer.record(&[Event::CardsMoved {
                from: super::super::ZoneId(tableau as u16),
                to: super::super::ZoneId(foundation as u16),
                count: 1,
            }]);
        }
        let score = |s: &Scorer| s.score(&game.view()).unwrap();
        scorer.record(&[Event::StockRecycled]);
        scorer.record(&[Event::StockRecycled]);
        assert_eq!(score(&scorer), 100, "first two recycles are free");
        scorer.record(&[Event::StockRecycled]);
        assert_eq!(score(&scorer), 80);
        scorer.undo();
        scorer.undo();
        scorer.record(&[Event::StockRecycled]);
        assert_eq!(score(&scorer), 100, "undo gives the free recycle back");
        scorer.record(&[Event::StockRecycled]);
        assert_eq!(score(&scorer), 80);
    }

    #[test]
    fn standard_time_penalty_and_bonus() {
        let (game, mut scorer) = klondike(ScoringMode::Standard, 3, 0);
        let spec = registry::lookup_str("klondike-draw1").unwrap().spec();
        let foundation = spec
            .zones
            .iter()
            .position(|z| z.role == ZoneRole::Foundation)
            .unwrap();
        let tableau = spec
            .zones
            .iter()
            .position(|z| z.role == ZoneRole::Tableau)
            .unwrap();
        for _ in 0..10 {
            scorer.record(&[Event::CardsMoved {
                from: super::super::ZoneId(tableau as u16),
                to: super::super::ZoneId(foundation as u16),
                count: 1,
            }]);
        }
        let view = game.view();
        assert_eq!(scorer.final_score(&view, 25, false), Some(100 - 4));
        assert_eq!(scorer.final_score(&view, 1000, false), Some(0));
        assert_eq!(scorer.final_score(&view, 100, true), Some(80 + 7000));
        assert_eq!(
            scorer.final_score(&view, 20, true),
            Some(96),
            "no bonus under 30s"
        );
    }

    #[test]
    fn replayed_standard_deal_matches_fixture() {
        let (mut game, mut scorer) = klondike(ScoringMode::Standard, 4, 0);
        greedy(&mut game, &mut scorer, 60);
        assert_eq!(scorer.len(), game.move_count());
        let score = scorer.score(&game.view()).unwrap();
        // Recompute independently from a replay of the same actions.
        let (mut again, mut rescorer) = klondike(ScoringMode::Standard, 4, 0);
        greedy(&mut again, &mut rescorer, 60);
        assert_eq!(rescorer.score(&again.view()), Some(score));
        assert_eq!(score, 75, "pinned fixture score");
        // Undo everything returns to zero.
        while game.undo() {
            scorer.undo();
        }
        assert_eq!(scorer.score(&game.view()), Some(0));
    }

    #[test]
    fn vegas_charges_ante_and_pays_per_foundation_card() {
        let (mut game, mut scorer) = klondike(ScoringMode::Vegas, 7, 1000);
        assert_eq!(
            scorer.score(&game.view()),
            Some(-52),
            "bankroll ignored outside cumulative"
        );
        greedy(&mut game, &mut scorer, 500);
        let view = game.view();
        let on_foundations: i32 = view
            .zones
            .iter()
            .filter(|z| z.role == ZoneRole::Foundation)
            .map(|z| z.cards.len() as i32)
            .sum();
        assert_eq!(scorer.score(&view), Some(-52 + 5 * on_foundations));
        assert_eq!(
            scorer.final_score(&view, 999, true),
            scorer.score(&view),
            "no time in Vegas"
        );
        assert_eq!(scorer.bankroll_after(1000), 1000);
    }

    #[test]
    fn vegas_cumulative_carries_bankroll() {
        let (game, scorer) = klondike(ScoringMode::VegasCumulative, 7, 40);
        assert_eq!(scorer.score(&game.view()), Some(-12));
        assert_eq!(scorer.bankroll_after(40), -12);
    }

    #[test]
    fn vegas_limits_passes_through_the_spec() {
        let one = registry::lookup_str("klondike-draw1").unwrap().spec();
        let three = registry::lookup_str("klondike-draw3").unwrap().spec();
        assert_eq!(
            ScoringMode::Vegas.restrict(one).stock.unwrap().redeals,
            Redeals::Limited(0)
        );
        assert_eq!(
            ScoringMode::VegasCumulative
                .restrict(three)
                .stock
                .unwrap()
                .redeals,
            Redeals::Limited(2)
        );
        assert_eq!(ScoringMode::Standard.restrict(one).stock, one.stock);

        // A draw-one Vegas game cannot recycle the waste.
        let (mut game, _) = klondike(ScoringMode::Vegas, 7, 0);
        while game
            .view()
            .zones
            .iter()
            .any(|z| z.role == ZoneRole::Stock && !z.cards.is_empty())
        {
            game.apply(Action::Draw).unwrap();
        }
        assert!(!game.can_apply(Action::Draw));
    }

    #[test]
    fn none_mode_shows_no_score() {
        let (game, scorer) = klondike(ScoringMode::None, 7, 0);
        assert!(!scorer.is_active());
        assert_eq!(scorer.score(&game.view()), None);
    }

    #[test]
    fn natural_scores() {
        let spider = registry::lookup_str("spider-1suit").unwrap();
        let game = spider.start(5).unwrap();
        let mut scorer = Scorer::new(spider.spec(), ScoreScheme::Spider, ScoringMode::Vegas, 0);
        assert_eq!(
            scorer.mode(),
            ScoringMode::Standard,
            "natural schemes ignore Vegas"
        );
        assert_eq!(scorer.score(&game.view()), Some(500));
        scorer.record(&[]);
        scorer.record(&[]);
        assert_eq!(scorer.score(&game.view()), Some(498));

        let golf = registry::lookup_str("golf-non-wrapping").unwrap();
        let game = golf.start(5).unwrap();
        let scorer = Scorer::new(golf.spec(), ScoreScheme::Golf, ScoringMode::Standard, 0);
        assert_eq!(scorer.score(&game.view()), Some(35));
        assert!(ScoreScheme::Golf.lower_is_better());

        let pyramid = registry::lookup_str("pyramid-single-pass").unwrap();
        let game = pyramid.start(5).unwrap();
        let scorer = Scorer::new(
            pyramid.spec(),
            ScoreScheme::Pyramid,
            ScoringMode::Standard,
            0,
        );
        assert_eq!(scorer.score(&game.view()), Some(0));
    }

    #[test]
    fn mode_keys_round_trip() {
        for mode in ScoringMode::ALL {
            assert_eq!(ScoringMode::from_key(mode.key()), Some(mode));
        }
        assert_eq!(ScoringMode::from_key("bogus"), None);
    }

    #[test]
    fn registry_schemes() {
        let scheme = |id| registry::lookup_str(id).unwrap().metadata().scoring;
        assert_eq!(scheme("klondike-draw1"), ScoreScheme::Klondike);
        assert_eq!(scheme("klondike-draw3"), ScoreScheme::Klondike);
        assert_eq!(scheme("spider-4suit"), ScoreScheme::Spider);
        assert_eq!(scheme("golf-non-wrapping"), ScoreScheme::Golf);
        assert_eq!(scheme("pyramid-single-pass"), ScoreScheme::Pyramid);
        assert_eq!(scheme("freecell"), ScoreScheme::None);
    }
}
