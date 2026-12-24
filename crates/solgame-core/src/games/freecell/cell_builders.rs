//! Shared construction for cell games with custom deals and foundation rules.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Suit;

pub(in crate::games) const ANY: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};
const DOWN: Link = Link {
    rank: RankStep::Descending,
    colour: ColourRule::Alternating,
    ..ANY
};
pub(super) const UP_SUITED: Link = Link {
    rank: RankStep::Ascending,
    suit: SuitRule::Same,
    ..ANY
};
const CLOSED: Link = Link {
    rank: RankStep::Never,
    ..ANY
};

pub(super) fn common(identity: BuiltinIdentity, decks: u8, columns: u8) -> GameSpec {
    let zones = (0..columns)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect();
    GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks,
        run_suits: None,
        zones,
        deal: Vec::new(),
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    }
}

pub(super) fn cell(index: u8, fan: bool) -> ZoneSpec {
    ZoneSpec::new(
        format!("cell{}", index + 1),
        ZoneRole::Cell,
        if fan { Layout::FanDown } else { Layout::Pile },
        (index, 0),
    )
    .capacity(if fan { 13 } else { 1 })
}

pub(super) fn homes(
    count: u8,
    fixed: bool,
    capacity: u8,
    offset: u8,
) -> impl Iterator<Item = ZoneSpec> {
    (0..count).map(move |i| {
        let zone = ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (offset + i, 0),
        )
        .capacity(capacity);
        if fixed {
            zone.fixed_suit(Suit::ALL[usize::from(i) % 4])
        } else {
            zone
        }
    })
}

pub(super) fn to_cell(from: ZoneRole, fan: bool) -> MoveRule {
    MoveRule {
        from,
        to: ZoneRole::Cell,
        max_run: if fan { MaxRun::Unlimited } else { MaxRun::One },
        run: if fan { DOWN } else { ANY },
        onto: CLOSED,
        empty: EmptyAccepts::Any,
    }
}

pub(super) fn routes(
    tableau_empty: EmptyAccepts,
    fan: bool,
    home_link: Link,
    home_empty: EmptyAccepts,
) -> Vec<MoveRule> {
    use ZoneRole::{Cell, Foundation, Tableau};
    [Tableau, Cell]
        .into_iter()
        .flat_map(|from| {
            [
                MoveRule {
                    from,
                    to: Tableau,
                    max_run: if from == Tableau || fan {
                        MaxRun::Unlimited
                    } else {
                        MaxRun::One
                    },
                    run: DOWN,
                    onto: DOWN,
                    empty: tableau_empty,
                },
                to_cell(from, fan),
                MoveRule {
                    from,
                    to: Foundation,
                    max_run: MaxRun::One,
                    run: ANY,
                    onto: home_link,
                    empty: home_empty,
                },
            ]
        })
        .collect()
}

pub(in crate::games) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in cell rules are valid");
    Arc::new(spec)
}
