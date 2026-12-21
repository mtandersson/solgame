//! Cell-family patiences assembled from shared, typed movement and opening rules.

use std::{num::NonZeroU8, sync::Arc};

use super::{freecell, spec::*};
use crate::{Rank, Suit};

pub const KING_ONLY_BAKERS: &str = "king-only-bakers-game";
pub const FOUR_COLOURS: &str = "four-colours";
pub const HEADQUARTERS: &str = "headquarters";
pub const CLINK: &str = "clink";
pub const DOUBLE_FREECELL_TRADITIONAL: &str = "double-freecell-traditional";
pub const FOOTLING: &str = "footling";

const ANY: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};
const DOWN: Link = Link {
    rank: RankStep::Descending,
    colour: ColourRule::Alternating,
    ..ANY
};
const UP_SUITED: Link = Link {
    rank: RankStep::Ascending,
    suit: SuitRule::Same,
    ..ANY
};
const CLOSED: Link = Link {
    rank: RankStep::Never,
    ..ANY
};

pub fn king_only_bakers() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(freecell::bakers());
    spec.id = GameId::new(KING_ONLY_BAKERS);
    spec.title = "King Only Baker’s Game".into();
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.empty = EmptyAccepts::Rank(Rank::King);
            if rule.from == ZoneRole::Tableau {
                rule.max_run = MaxRun::FreeCellsOnly;
            }
        }
    }
    spec.rules.push(to_cell(ZoneRole::Cell, false));
    finish(spec)
}

pub fn four_colours() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = common(FOUR_COLOURS, "Four Colours", 1, 7);
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        let i = i as u8;
        spec.zones.push(cell(i, false).fixed_suit(suit));
    }
    spec.zones.extend(homes(4, true, 13, 4));
    spec.deal = vec![DealStep::OpenBySuit { role: Tableau }];
    spec.rules = routes(
        EmptyAccepts::Any,
        false,
        UP_SUITED,
        EmptyAccepts::Rank(Rank::Ace),
    );
    finish(spec)
}

pub fn headquarters() -> Arc<GameSpec> {
    let mut spec = common(HEADQUARTERS, "Headquarters", 2, 8);
    spec.zones.extend((0..6).map(|i| cell(i, true)));
    spec.zones.extend(homes(8, true, 13, 0));
    spec.deal = vec![DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![13; 8],
        face_up_tail: 13,
    }];
    spec.rules = routes(
        EmptyAccepts::None,
        true,
        UP_SUITED,
        EmptyAccepts::Rank(Rank::Ace),
    );
    finish(spec)
}

pub fn double_freecell_traditional() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = common(
        DOUBLE_FREECELL_TRADITIONAL,
        "Double FreeCell (Traditional)",
        2,
        10,
    );
    for zone in &mut spec.zones {
        zone.grid.1 = 2;
    }
    spec.zones.extend((0..8).map(|i| {
        let mut zone = cell(i, false);
        zone.grid.1 = 1;
        zone
    }));
    spec.zones.extend(homes(8, true, 13, 0));
    spec.deal = vec![DealStep::RoundRobin {
        role: Tableau,
        face_up: true,
    }];
    spec.rules = routes(
        EmptyAccepts::Any,
        false,
        UP_SUITED,
        EmptyAccepts::Rank(Rank::Ace),
    );
    for rule in &mut spec.rules {
        if rule.from == Tableau && rule.to == Tableau {
            rule.max_run = MaxRun::FreeCells;
        }
    }
    finish(spec)
}

pub fn clink() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut spec = common(CLINK, "Clink", 1, 8);
    spec.zones.extend((0..2).map(|i| cell(i, false)));
    spec.zones.extend(homes(2, false, 26, 3));
    spec.deal = vec![
        DealStep::RankToColourPiles {
            role: Foundation,
            rank: Rank::Ace,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![6; 8],
            face_up_tail: 6,
        },
        DealStep::OneEach {
            role: Cell,
            face_up: true,
        },
    ];
    spec.rules = routes(
        EmptyAccepts::Any,
        false,
        Link {
            rank: RankStep::AscendingWrap,
            colour: ColourRule::Alternating,
            ..ANY
        },
        EmptyAccepts::None,
    );
    finish(spec)
}

pub fn footling() -> Arc<GameSpec> {
    let mut spec = common(FOOTLING, "Footling", 1, 8);
    spec.zones.extend((0..4).map(|i| cell(i, false)));
    spec.zones.push(
        ZoneSpec::new("foundation", ZoneRole::Foundation, Layout::Pile, (5, 0))
            .capacity(52)
            .rank_groups(NonZeroU8::new(4).unwrap()),
    );
    spec.deal = vec![DealStep::RoundRobin {
        role: ZoneRole::Tableau,
        face_up: true,
    }];
    spec.rules = routes(EmptyAccepts::Any, false, ANY, EmptyAccepts::Rank(Rank::Ace));
    finish(spec)
}

fn common(id: &str, title: &str, decks: u8, columns: u8) -> GameSpec {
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
        id: GameId::new(id),
        title: title.into(),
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
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    }
}

fn cell(index: u8, fan: bool) -> ZoneSpec {
    ZoneSpec::new(
        format!("cell{}", index + 1),
        ZoneRole::Cell,
        if fan { Layout::FanDown } else { Layout::Pile },
        (index, 0),
    )
    .capacity(if fan { 13 } else { 1 })
}

fn homes(count: u8, fixed: bool, capacity: u8, offset: u8) -> impl Iterator<Item = ZoneSpec> {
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

fn to_cell(from: ZoneRole, fan: bool) -> MoveRule {
    MoveRule {
        from,
        to: ZoneRole::Cell,
        max_run: if fan { MaxRun::Unlimited } else { MaxRun::One },
        run: if fan { DOWN } else { ANY },
        onto: CLOSED,
        empty: EmptyAccepts::Any,
    }
}

fn routes(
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

fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in cell rules are valid");
    Arc::new(spec)
}
