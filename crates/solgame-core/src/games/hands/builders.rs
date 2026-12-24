//! Squares of cards whose rows and columns count as hands.

use std::sync::Arc;

use crate::engine::hands::HandPoints;
use crate::engine::registry::{BoardProfile, BuiltinIdentity, DesktopProfile, Grid};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, HandRule, Layout, Link, MaxRun, MoveRule, RankStep,
    RefillRule, WinRule, ZoneRole, ZoneSpec,
};

use ZoneRole::{Stock, Tableau, Waste};

pub(super) const DESKTOP: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Even),
    ..DesktopProfile::DEFAULT
};

pub(super) const POKER_POINTS: &str = "A pair earns 2 points, two pairs 5, three of a kind 10, a straight 15, a flush 20, a full house 25, four of a kind 50, a straight flush 75 and a royal flush 100. A hand counts only as the best of these.";
pub(super) const ANY_ORDER: &str =
    "The cards of a hand may lie in any order. In a straight the Ace is low or high.";
pub(super) const CRIBBAGE_POINTS: &str = "Each group of cards that adds up to 15 earns 2 points, with an Ace as 1 and court cards as 10. Each pair earns 2. The longest run of three or more ranks in a row earns a point for each card, once for every way to make it. Four cards of one suit earn 4, and 5 if the starter is of that suit too.";
pub(super) const JACKS: &str = "A Jack in a hand earns 1 point if it is of the starter's suit. A Jack as the starter earns 2 points once.";

fn move_one(from: ZoneRole, to: ZoneRole, rank: RankStep, empty: EmptyAccepts) -> MoveRule {
    MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: Link::ANY,
        onto: Link { rank, ..Link::ANY },
        empty,
    }
}

/// A square of single cards that is won with `goal` points.
fn square(identity: BuiltinIdentity, rule: HandRule, goal: u16) -> GameSpec {
    let size = rule.size;
    let mut zones: Vec<_> = (0..size * size)
        .map(|i| {
            let at = (i % size, i / size);
            ZoneSpec::new(format!("place{}", i + 1), Tableau, Layout::Pile, at).capacity(1)
        })
        .collect();
    zones.push(ZoneSpec::stock((size, 0)));
    GameSpec {
        zones,
        hands: Some(rule),
        win: WinRule::HandPoints(goal),
        ..GameSpec::named(identity)
    }
}

fn next_card(column: u8) -> ZoneSpec {
    ZoneSpec::new("waste", Waste, Layout::Pile, (column, 1)).capacity(1)
}

const fn one_each(role: ZoneRole) -> DealStep {
    DealStep::OneEach {
        role,
        face_up: true,
    }
}

/// The player puts one card after the other in an empty place, where it stays.
pub(super) fn placed(
    identity: BuiltinIdentity,
    points: HandPoints,
    size: u8,
    goal: u16,
) -> Arc<GameSpec> {
    let rule = HandRule {
        points,
        size,
        columns: true,
        swaps: false,
        rounds: None,
    };
    let mut spec = square(identity, rule, goal);
    spec.zones.push(next_card(size));
    spec.deal = vec![one_each(Waste), DealStep::REST];
    spec.rules = vec![move_one(Waste, Tableau, RankStep::Never, EmptyAccepts::Any)];
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Waste,
        fallback: None,
    });
    spec.finish()
}

/// The square is full from the start, and any two of its cards may change places.
pub(super) fn swapped(
    identity: BuiltinIdentity,
    points: HandPoints,
    size: u8,
    goal: u16,
) -> Arc<GameSpec> {
    let rule = HandRule {
        points,
        size,
        columns: points != HandPoints::PatHands,
        swaps: true,
        rounds: None,
    };
    let mut spec = square(identity, rule, goal);
    spec.deal = vec![one_each(Tableau)];
    if points == HandPoints::Cribbage {
        spec.zones.push(next_card(size));
        spec.deal.push(one_each(Waste));
    }
    spec.deal.push(DealStep::REST);
    spec.rules = vec![move_one(Tableau, Tableau, RankStep::Any, EmptyAccepts::Any)];
    spec.finish()
}

/// Rounds of cribbage: two of six cards go to the crib.
pub(super) fn rounds(identity: BuiltinIdentity, rounds: u8, goal: u16) -> Arc<GameSpec> {
    use ZoneRole::{Cell, Discard};
    let pile = |name: &str, role, at| ZoneSpec::new(name, role, Layout::Pile, at);
    let mut zones: Vec<_> = (0..6)
        .map(|i| pile(&format!("hand{}", i + 1), Tableau, (2 + i, 1)).capacity(1))
        .collect();
    zones.extend((0..4).map(|i| pile(&format!("crib{}", i + 1), Cell, (2 + i, 0)).capacity(1)));
    zones.extend([
        ZoneSpec::stock((0, 0)),
        pile("waste", Waste, (0, 1)).capacity(1),
        pile("discard", Discard, (8, 0)),
    ]);
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::Heights {
                role: Cell,
                heights: vec![1, 1, 0, 0],
                face_up_tail: 0,
            },
            one_each(Tableau),
            DealStep::REST,
        ],
        rules: vec![move_one(Tableau, Cell, RankStep::Never, EmptyAccepts::Any)],
        deal_row: Some(crate::engine::DealRowRule {
            to: Tableau,
            require_no_empty: false,
            width: crate::engine::DealRowWidth::AllowFinalPartial,
            per_pile: 1,
            redeals: 0,
        }),
        hands: Some(HandRule {
            points: HandPoints::Cribbage,
            size: 6,
            columns: false,
            swaps: false,
            rounds: Some(rounds),
        }),
        win: WinRule::HandPoints(goal),
        ..GameSpec::named(identity)
    };
    spec.finish()
}
