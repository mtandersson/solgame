//! Pairing patiences with automatic, single-card-grid supply.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const ACES_SQUARE: &str = "aces-square";
pub const NEIGHBOUR: &str = "neighbour";

pub const ELEVENS: &str = "elevens";
pub const TENS: &str = "tens";
pub const FIFTEENS: &str = "fifteens";

pub fn elevens() -> Arc<GameSpec> {
    group_grid(
        ELEVENS,
        "Elevens",
        9,
        3,
        GroupRule {
            total: 11,
            highest_numeric: Rank::Ten,
            numeric_min: 2,
            numeric_max: 2,
            special: SpecialGroup::DistinctThree([Rank::Jack, Rank::Queen, Rank::King]),
        },
    )
}

pub fn tens() -> Arc<GameSpec> {
    group_grid(
        TENS,
        "Tens",
        13,
        5,
        GroupRule {
            total: 10,
            highest_numeric: Rank::Nine,
            numeric_min: 2,
            numeric_max: 2,
            special: SpecialGroup::SameRankFour(Rank::Ten),
        },
    )
}

pub fn fifteens() -> Arc<GameSpec> {
    group_grid(
        FIFTEENS,
        "Fifteens",
        16,
        4,
        GroupRule {
            total: 15,
            highest_numeric: Rank::Nine,
            numeric_min: 2,
            numeric_max: 9,
            special: SpecialGroup::SameRankFour(Rank::Ten),
        },
    )
}

fn group_grid(id: &str, name: &str, slots: u8, width: u8, rule: GroupRule) -> Arc<GameSpec> {
    let mut spec = grid(
        id,
        name,
        slots,
        width,
        PairMatch::Group(rule),
        PairReach::Any,
        SingleRemoval::Never,
    );
    spec.refill = Some(RefillRule {
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    checked(spec)
}

pub fn aces_square() -> Arc<GameSpec> {
    let mut spec = grid(
        ACES_SQUARE,
        "Aces Square",
        16,
        4,
        PairMatch::SameSuitNonAce,
        PairReach::RowOrColumn,
        SingleRemoval::Never,
    );
    spec.refill = Some(RefillRule {
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.win = WinRule::CountIn {
        role: ZoneRole::Discard,
        count: 48,
    };
    checked(spec)
}

pub fn neighbour() -> Arc<GameSpec> {
    let mut spec = grid(
        NEIGHBOUR,
        "Neighbour",
        25,
        5,
        PairMatch::Sum(13),
        PairReach::Neighbors { diagonal: true },
        SingleRemoval::Rank(Rank::King),
    );
    spec.compaction = Some(CompactionRule {
        to: ZoneRole::Tableau,
        trigger: CompactionTrigger::AfterRemoval,
    });
    checked(spec)
}

fn grid(
    id: &str,
    name: &str,
    slots: u8,
    width: u8,
    matching: PairMatch,
    reach: PairReach,
    single: SingleRemoval,
) -> GameSpec {
    let mut zones = (0..slots)
        .map(|i| {
            let (col, row) = (i % width, i / width);
            // Give the four-wide lattice an extra left column for its supply.
            let (grid, layout) = if matching == PairMatch::SameSuitNonAce
                || matches!(matching, PairMatch::Group(_))
            {
                ((col + 2, row), Layout::FanDown)
            } else {
                ((col, row), Layout::Pile)
            };
            ZoneSpec::new(format!("grid{}", i + 1), ZoneRole::Tableau, layout, grid).capacity(1)
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 1),
    ));
    GameSpec {
        id: GameId::new(id),
        title: name.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching,
            reach,
            single,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    }
}

fn checked(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate()
        .expect("valid automatic-supply pairing game");
    Arc::new(spec)
}
