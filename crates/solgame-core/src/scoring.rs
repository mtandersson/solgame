//! Pure per-deal scoring for classic Klondike. This layer observes a successful
//! engine action's events; it does not choose, permit or reject moves.
//!
//! Standard starts at zero: +5 waste to tableau, +10 to foundation, −15
//! foundation to tableau, +5 for revealing a tableau card. Recycling costs
//! 100 in Draw 1, or 20 starting when the third pass is recycled in Draw 3.
//! The action subtotal floors at zero after each action. Displayed score
//! subtracts two points per completed ten seconds of supplied active time,
//! also floored at zero. This is a deliberately defined subset: no win bonus
//! or undo surcharge. Vegas uses simulated points only: −52 per new deal and
//! +5 for every new foundation card, removed if it leaves a foundation.
//!
//! Keep a copy with each validated board revision to undo or redo the exact
//! action subtotal and recycle count. Active time, rules mode changes,
//! cumulative bankrolls, storage, and display are the caller's responsibility.

use crate::engine::{
    golf::GOLF_NON_WRAPPING,
    klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3, VEGAS_DRAW1, VEGAS_DRAW3},
    pyramid::PYRAMID,
    spider::{SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
    Event, Game as _, GameSpec, GapGrid, RuleGame, WinRule, ZoneId, ZoneRole,
};
use crate::Rank;
use std::time::Duration;

/// Per-deal calculations currently supported by the core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    None,
    Standard,
    Vegas,
}

/// Scoring capabilities are keyed to an exact game profile so Vegas
/// points cannot be attached to a classic deal with unlimited recycles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    KlondikeDrawOne,
    KlondikeDrawThree,
    VegasDrawOne,
    VegasDrawThree,
}

impl Profile {
    pub fn from_spec(spec: &GameSpec) -> Option<Self> {
        Self::for_game_id(spec.id.as_str())
    }

    pub(crate) fn for_game_id(id: &str) -> Option<Self> {
        match id {
            KLONDIKE_DRAW1 => Some(Self::KlondikeDrawOne),
            KLONDIKE_DRAW3 => Some(Self::KlondikeDrawThree),
            VEGAS_DRAW1 => Some(Self::VegasDrawOne),
            VEGAS_DRAW3 => Some(Self::VegasDrawThree),
            _ => None,
        }
    }

    pub const fn modes(self) -> &'static [Mode] {
        match self {
            Self::KlondikeDrawOne | Self::KlondikeDrawThree => &[Mode::None, Mode::Standard],
            Self::VegasDrawOne | Self::VegasDrawThree => &[Mode::Vegas],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    profile: Profile,
    mode: Mode,
    subtotal: i64,
    recycles: u32,
}

impl Score {
    /// Returns no score when disabled or the game has no scoring profile.
    pub fn start(spec: &GameSpec, mode: Mode) -> Option<Self> {
        let profile = Profile::from_spec(spec)?;
        if !profile.modes().contains(&mode) {
            return None;
        }
        let subtotal = match mode {
            Mode::None => return None,
            Mode::Standard => 0,
            Mode::Vegas => -52,
        };
        Some(Self {
            profile,
            mode,
            subtotal,
            recycles: 0,
        })
    }

    pub const fn mode(self) -> Mode {
        self.mode
    }

    /// The mode's per-deal score at the supplied active-play elapsed time.
    pub fn points(self, elapsed: Duration) -> i64 {
        match self.mode {
            Mode::Standard => (self.subtotal - (elapsed.as_secs() / 10 * 2) as i64).max(0),
            Mode::Vegas | Mode::None => self.subtotal,
        }
    }

    /// Score exactly one successful action's event batch. A mismatched game
    /// profile returns `None` rather than interpreting somebody else's zones.
    pub fn after(mut self, spec: &GameSpec, events: &[Event]) -> Option<Self> {
        if Profile::from_spec(spec) != Some(self.profile) {
            return None;
        }
        let role = |id: ZoneId| spec.zones.get(id.index()).map(|zone| zone.role);
        for event in events {
            let delta = match (self.mode, *event) {
                (Mode::Standard, Event::CardsMoved { from, to, count }) => {
                    let unit = match (role(from), role(to)) {
                        (Some(ZoneRole::Foundation), Some(ZoneRole::Tableau)) => -15,
                        (Some(ZoneRole::Waste), Some(ZoneRole::Tableau)) => 5,
                        (Some(ZoneRole::Tableau | ZoneRole::Waste), Some(ZoneRole::Foundation)) => {
                            10
                        }
                        _ => 0,
                    };
                    unit * i64::from(count)
                }
                (
                    Mode::Standard,
                    Event::CardFlipped {
                        zone,
                        face_up: true,
                        ..
                    },
                ) if role(zone) == Some(ZoneRole::Tableau) => 5,
                (Mode::Standard, Event::StockRecycled) => {
                    self.recycles = self.recycles.saturating_add(1);
                    match self.profile {
                        Profile::KlondikeDrawOne => -100,
                        Profile::KlondikeDrawThree if self.recycles >= 3 => -20,
                        _ => 0,
                    }
                }
                (Mode::Vegas, Event::CardsMoved { from, to, count }) => {
                    let incoming = role(to) == Some(ZoneRole::Foundation);
                    let outgoing = role(from) == Some(ZoneRole::Foundation);
                    (i64::from(incoming) - i64::from(outgoing)) * 5 * i64::from(count)
                }
                _ => 0,
            };
            self.subtotal = self.subtotal.saturating_add(delta);
        }
        if self.mode == Mode::Standard {
            self.subtotal = self.subtotal.max(0);
        }
        Some(self)
    }
}

/// Scores that belong to the game itself rather than to a chosen mode. They
/// are read from the table and the move count, so undo and redo need no
/// bookkeeping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Natural {
    /// 500, minus one per move, plus 100 per completed run.
    Spider,
    /// Cards left in the tableau; lower is better.
    Golf,
    /// Five points per card cleared from the pyramid (waste cards don't count).
    Pyramid,
    /// Five points per card found, less one for each turn without a pair.
    Memory,
    /// The points of the hands on the table.
    Hands,
    /// Every other game: five points per card brought home, see
    /// [`RuleGame::cards_home`].
    Home,
}

impl Natural {
    pub fn of(spec: &GameSpec) -> Self {
        match spec.id.as_str() {
            SPIDER_1SUIT | SPIDER_2SUIT | SPIDER_4SUIT | SPIDERETTE => Self::Spider,
            GOLF_NON_WRAPPING => Self::Golf,
            PYRAMID => Self::Pyramid,
            _ if spec.is_memory() => Self::Memory,
            _ if spec.hands.is_some() => Self::Hands,
            _ => Self::Home,
        }
    }

    /// Whether a lower score is the better one (for best-score records).
    pub const fn lower_is_better(self) -> bool {
        matches!(self, Self::Golf)
    }

    /// Whether an unfinished deal's score says how well it went. In Spider the
    /// starting points would make barely touched deals look good.
    pub const fn ranks_unfinished(self) -> bool {
        matches!(
            self,
            Self::Golf | Self::Pyramid | Self::Home | Self::Memory | Self::Hands
        )
    }

    /// Whether a recorded score is possible at all in a game with `decks` decks.
    pub const fn allows(self, points: i64, decks: u8) -> bool {
        match self {
            Self::Spider => points <= 1300,
            Self::Golf => 0 <= points && points <= 35,
            Self::Pyramid => 0 <= points && points <= 140 && points % 5 == 0,
            Self::Hands => 0 <= points && points <= 1000,
            Self::Memory => 0 <= points && points <= 260 * decks as i64,
            Self::Home => 0 <= points && points <= 260 * decks as i64 && points % 5 == 0,
        }
    }

    /// What the score adds to the overall score, where higher is always better:
    /// Golf counts the cards cleared instead of the cards left.
    pub fn overall(self, points: i64) -> i64 {
        match self {
            Self::Golf => 5 * (35 - points),
            _ => points.max(0),
        }
    }

    /// How the score works, for the rules help.
    pub fn describe(self, spec: &GameSpec) -> &'static str {
        match self {
            Self::Spider => "Start with 500 points. Each move costs 1 point and each finished run earns 100.",
            Self::Golf => "The score is the number of cards left in the columns, so lower is better.",
            Self::Pyramid => "Each card cleared from the pyramid earns 5 points.",
            Self::Memory => {
                "Each card you find earns 5 points, and each turn of two cards without a pair costs 1."
            }
            Self::Hands => "The score is what the hands are worth together.",
            Self::Home => match spec.win {
                WinRule::AllCardsIn(ZoneRole::Foundation)
                | WinRule::CountIn {
                    role: ZoneRole::Foundation,
                    ..
                } => "Each card on a foundation earns 5 points.",
                WinRule::AllCardsIn(_)
                | WinRule::CountIn { .. }
                | WinRule::RestInPlace { .. } => {
                    "Each card removed from play earns 5 points."
                }
                WinRule::ZonesEmpty(ZoneRole::Stock) => {
                    "Each card that has left the stock earns 5 points."
                }
                WinRule::ZonesEmpty(_) => "Each card cleared from the board earns 5 points.",
                WinRule::AllFaceUp => "Each card turned face up earns 5 points.",
                WinRule::SortedColumns(_) => "Each card in a finished column earns 5 points.",
                WinRule::ColoursApart(_) => "Each card on its own side of the table earns 5 points.",
                WinRule::Gallery(_) | WinRule::InPlace => "Each card in its right place earns 5 points.",
                WinRule::FoursInColumns => "Each finished pile of four cards earns 20 points.",
                WinRule::PilesLeft { .. } if spec.stock.is_some() => {
                    "Each card played from the waste to the columns earns 5 points."
                }
                WinRule::PilesLeft { .. } => "Each pile moved onto another earns 5 points.",
                WinRule::HandPoints(_) => "The score is what the hands are worth together.",
                WinRule::SuitedGapRows(GapGrid { ring: true, .. }) => {
                    "Each card that follows its Ace in suit without a gap, and the Ace, earns 5 points."
                }
                WinRule::SuitedGapRows(GapGrid { ranks: (Rank::Ace, _), .. }) => {
                    "Each card in its right place, in suit from the Ace at the left of a row, earns 5 points."
                }
                WinRule::SuitedGapRows(_) => {
                    "Each card in its right place, in suit from the 2 at the left of a row, earns 5 points."
                }
            },
        }
    }

    /// The score of `game` as it lies now.
    pub fn points(self, game: &RuleGame) -> i64 {
        let view = game.view();
        let cards = |role: ZoneRole| -> i64 {
            view.zones
                .iter()
                .filter(|zone| zone.role == role)
                .map(|zone| zone.cards.len() as i64)
                .sum()
        };
        match self {
            Self::Spider => {
                500 - game.move_count() as i64 + 100 * (cards(ZoneRole::Foundation) / 13)
            }
            Self::Golf => cards(ZoneRole::Tableau),
            Self::Pyramid => {
                let cells = view
                    .zones
                    .iter()
                    .filter(|zone| zone.role == ZoneRole::Pyramid)
                    .count() as i64;
                5 * (cells - cards(ZoneRole::Pyramid))
            }
            Self::Memory => {
                let found = game.cards_home() as i64;
                let turns = game.move_count() as i64 / 2;
                (5 * found - (turns - found / 2)).max(0)
            }
            Self::Hands => game.hand_points().into(),
            Self::Home => 5 * game.cards_home() as i64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{
        golf::golf,
        klondike::{klondike, vegas},
    };
    use crate::DrawProfile;

    #[test]
    fn draw_three_charges_only_the_third_and_later_recycles() {
        let spec = klondike(3);
        let move_event = Event::CardsMoved {
            from: spec.zones_of(ZoneRole::Tableau)[0],
            to: spec.zones_of(ZoneRole::Foundation)[0],
            count: 10,
        };
        let mut score = Score::start(&spec, Mode::Standard)
            .unwrap()
            .after(&spec, &[move_event])
            .unwrap();
        for points in [100, 100, 80, 60] {
            score = score.after(&spec, &[Event::StockRecycled]).unwrap();
            assert_eq!(score.points(Duration::ZERO), points);
        }
        assert_eq!(score.points(Duration::from_secs(29)), 56);
        assert_eq!(score.points(Duration::MAX), 0);
        assert!(score.after(&klondike(1), &[]).is_none());
    }

    #[test]
    fn foundation_returns_and_unscored_games_have_explicit_results() {
        let spec = klondike(1);
        let draw = spec.zones_of(ZoneRole::Tableau)[0];
        let foundation = spec.zones_of(ZoneRole::Foundation)[0];
        let vegas_rules = vegas(DrawProfile::One);
        assert!(Score::start(&spec, Mode::Vegas).is_none());
        assert!(Score::start(&vegas_rules, Mode::Standard).is_none());
        let mut vegas = Score::start(&vegas_rules, Mode::Vegas).unwrap();
        assert!(vegas.after(&spec, &[]).is_none());
        let mut standard = Score::start(&spec, Mode::Standard).unwrap();
        let mut points = Vec::new();
        for (from, to) in [(draw, foundation), (foundation, draw), (draw, foundation)] {
            let ev = [Event::CardsMoved { from, to, count: 1 }];
            standard = standard.after(&spec, &ev).unwrap();
            vegas = vegas.after(&vegas_rules, &ev).unwrap();
            points.push((standard.points(Duration::ZERO), vegas.points(Duration::MAX)));
        }
        assert_eq!(points, [(10, -47), (0, -52), (10, -47)]);
        assert!(Score::start(&spec, Mode::None).is_none());
        assert!(Score::start(&golf(), Mode::Standard).is_none());
    }

    #[test]
    fn natural_scores_read_the_table() {
        use crate::engine::{registry, Action, RuleGame};

        let lookup = |id| registry::lookup_str(id).unwrap();
        assert_eq!(Natural::of(&klondike(1)), Natural::Home);

        let spider = lookup(SPIDER_1SUIT);
        let mut game = spider.start(5).unwrap();
        let natural = Natural::of(spider.spec());
        assert_eq!(natural, Natural::Spider);
        assert_eq!(natural.points(&game), 500);
        for _ in 0..2 {
            let action = game.legal_actions()[0];
            game.apply(action).unwrap();
        }
        assert_eq!(natural.points(&game), 498);

        let golf_entry = lookup(GOLF_NON_WRAPPING);
        let game = golf_entry.start(5).unwrap();
        let natural = Natural::of(golf_entry.spec());
        assert_eq!(natural.points(&game), 35);
        assert!(natural.lower_is_better());
        assert_eq!(Natural::of(&golf()), Natural::Golf);

        let pyramid = lookup(PYRAMID);
        let mut game: RuleGame = pyramid.start(5).unwrap();
        let natural = Natural::of(pyramid.spec());
        assert_eq!(natural.points(&game), 0);
        let left = |g: &RuleGame| -> i64 {
            g.view()
                .zones
                .iter()
                .filter(|z| z.role == ZoneRole::Pyramid)
                .map(|z| z.cards.len() as i64)
                .sum()
        };
        for _ in 0..60 {
            let Some(action): Option<Action> = game.legal_actions().into_iter().next() else {
                break;
            };
            game.apply(action).unwrap();
            assert_eq!(natural.points(&game), 5 * (28 - left(&game)));
        }
    }

    #[test]
    fn every_game_scores_its_progress_and_undo_takes_points_back() {
        use crate::engine::registry;

        for entry in registry::entries() {
            let id = entry.id();
            let natural = Natural::of(entry.spec());
            let mut game = entry.start(5).unwrap();
            let start = natural.points(&game);
            let mut seen = vec![start];
            for _ in 0..60 {
                let Some(action) = game.legal_actions().into_iter().next() else {
                    break;
                };
                game.apply(action).unwrap();
                seen.push(natural.points(&game));
                assert!(
                    natural.allows(natural.points(&game), entry.spec().decks),
                    "{id}: {}",
                    natural.points(&game)
                );
            }
            while let Some(points) = seen.pop().filter(|_| !entry.spec().is_memory()) {
                assert_eq!(natural.points(&game), points, "{id}");
                assert_eq!(game.undo(), !seen.is_empty(), "{id}");
            }
            assert!(natural.describe(entry.spec()).ends_with('.'));
        }
    }

    #[test]
    fn the_overall_score_counts_golf_upwards_and_never_below_zero() {
        assert_eq!(Natural::Golf.overall(35), 0);
        assert_eq!(Natural::Golf.overall(0), 175);
        assert_eq!(Natural::Spider.overall(-20), 0);
        assert_eq!(Natural::Home.overall(260), 260);
    }
}
