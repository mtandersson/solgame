//! Shared construction for cell games with custom deals and foundation rules.

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Suit;

pub(in crate::games) const ANY: Link = Link::ANY;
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
    let zones = ZoneSpec::columns(columns).collect();
    GameSpec {
        decks,
        zones,
        deal: Vec::new(),
        rules: Vec::new(),
        ..GameSpec::named(identity)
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
