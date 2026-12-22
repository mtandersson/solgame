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
    Event, GameSpec, View, ZoneId, ZoneRole,
};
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
}

impl Natural {
    pub fn from_spec(spec: &GameSpec) -> Option<Self> {
        match spec.id.as_str() {
            SPIDER_1SUIT | SPIDER_2SUIT | SPIDER_4SUIT | SPIDERETTE => Some(Self::Spider),
            GOLF_NON_WRAPPING => Some(Self::Golf),
            PYRAMID => Some(Self::Pyramid),
            _ => None,
        }
    }

    /// Whether a lower score is the better one (for best-score records).
    pub const fn lower_is_better(self) -> bool {
        matches!(self, Self::Golf)
    }

    /// Whether an unfinished deal's score says how well it went. In Spider the
    /// starting points would make barely touched deals look good.
    pub const fn ranks_unfinished(self) -> bool {
        matches!(self, Self::Golf | Self::Pyramid)
    }

    /// Whether a recorded score is possible in this game at all.
    pub const fn allows(self, points: i64) -> bool {
        match self {
            Self::Spider => points <= 1300,
            Self::Golf => 0 <= points && points <= 35,
            Self::Pyramid => 0 <= points && points <= 140 && points % 5 == 0,
        }
    }

    /// The score for the table in `view` after `moves` applied actions.
    pub fn points(self, view: &View<'_>, moves: usize) -> i64 {
        let cards = |role: ZoneRole| -> i64 {
            view.zones
                .iter()
                .filter(|zone| zone.role == role)
                .map(|zone| zone.cards.len() as i64)
                .sum()
        };
        match self {
            Self::Spider => 500 - moves as i64 + 100 * (cards(ZoneRole::Foundation) / 13),
            Self::Golf => cards(ZoneRole::Tableau),
            Self::Pyramid => {
                let cells = view
                    .zones
                    .iter()
                    .filter(|zone| zone.role == ZoneRole::Pyramid)
                    .count() as i64;
                5 * (cells - cards(ZoneRole::Pyramid))
            }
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
        use crate::engine::{registry, Action, Game as _, RuleGame};

        let lookup = |id| registry::lookup_str(id).unwrap();
        assert_eq!(Natural::from_spec(&klondike(1)), None);

        let spider = lookup(SPIDER_1SUIT);
        let game = spider.start(5).unwrap();
        let natural = Natural::from_spec(spider.spec()).unwrap();
        assert_eq!(natural, Natural::Spider);
        assert_eq!(natural.points(&game.view(), 0), 500);
        assert_eq!(natural.points(&game.view(), 2), 498);

        let golf_entry = lookup(GOLF_NON_WRAPPING);
        let game = golf_entry.start(5).unwrap();
        let natural = Natural::from_spec(golf_entry.spec()).unwrap();
        assert_eq!(natural.points(&game.view(), 0), 35);
        assert!(natural.lower_is_better());
        assert_eq!(Natural::from_spec(&golf()), Some(Natural::Golf));

        let pyramid = lookup(PYRAMID);
        let mut game: RuleGame = pyramid.start(5).unwrap();
        let natural = Natural::from_spec(pyramid.spec()).unwrap();
        assert_eq!(natural.points(&game.view(), 0), 0);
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
            assert_eq!(
                natural.points(&game.view(), game.move_count()),
                5 * (28 - left(&game))
            );
        }
    }
}
