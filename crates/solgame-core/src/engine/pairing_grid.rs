//! Pairing patiences with automatic, single-card-grid supply.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const ACES_SQUARE: &str = "aces-square";
pub const NEIGHBOUR: &str = "neighbour";

pub fn aces_square() -> Arc<GameSpec> {
    let mut spec = grid(
        ACES_SQUARE,
        "Aces Square",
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
    width: u8,
    matching: PairMatch,
    reach: PairReach,
    single: SingleRemoval,
) -> GameSpec {
    let mut zones = (0..width * width)
        .map(|i| {
            let (col, row) = (i % width, i / width);
            // Give the four-wide lattice an extra left column for its supply.
            let (grid, layout) = if width == 4 {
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
