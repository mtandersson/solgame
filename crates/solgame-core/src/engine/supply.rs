//! Stock and reserve patiences assembled from the shared engine's typed actions.

use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const CONGRESS: &str = "congress";
pub const CARPET: &str = "carpet";
pub const ROYAL_EAST: &str = "royal-east";
pub const EAGLE_WING: &str = "eagle-wing";
pub const AULD_LANG_SYNE: &str = "auld-lang-syne";

const ANY: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};

pub fn congress() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let mut spec = game(CONGRESS, "Congress", 2);
    spec.zones = supply((0, 0), (1, 0));
    spec.zones.extend(homes(
        [
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
            (5, 0),
            (5, 1),
            (5, 2),
            (5, 3),
        ],
        true,
    ));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        [
            (3, 0),
            (6, 0),
            (3, 1),
            (6, 1),
            (3, 2),
            (6, 2),
            (3, 3),
            (6, 3),
        ],
        None,
    ));
    spec.deal = vec![up(Tableau), up(Waste), stock_rest()];
    spec.rules = builds(
        [Tableau, Waste],
        Tableau,
        Link {
            rank: RankStep::Descending,
            ..ANY
        },
        EmptyAccepts::None,
    );
    spec.rules.extend(builds(
        [Tableau, Waste],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.refill = Some(RefillRule {
        from: Waste,
        to: Tableau,
        fallback: Some(Stock),
    });
    checked(spec)
}

pub fn carpet() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Waste};
    let mut spec = game(CARPET, "Carpet", 1);
    spec.zones = supply((0, 0), (0, 1));
    spec.zones
        .extend(homes([(1, 1), (7, 1), (1, 2), (7, 2)], true));
    spec.zones.extend(piles(
        Reserve,
        "carpet",
        (0..4).flat_map(|row| (2..7).map(move |col| (col, row))),
        Some(1),
    ));
    spec.deal = vec![aces_home(true), up(Reserve), up(Waste), stock_rest()];
    spec.rules = builds(
        [Reserve, Waste],
        Foundation,
        suited(RankStep::Ascending),
        EmptyAccepts::Rank(Rank::Ace),
    );
    spec.rules.extend(builds(
        [Waste],
        Reserve,
        Link {
            rank: RankStep::Never,
            ..ANY
        },
        EmptyAccepts::Any,
    ));
    checked(spec)
}

pub fn royal_east() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let mut spec = game(ROYAL_EAST, "Royal East", 1);
    spec.zones = supply((1, 1), (2, 1));
    spec.zones
        .extend(homes([(4, 0), (6, 0), (4, 2), (6, 2)], true));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        [(5, 0), (4, 1), (5, 1), (6, 1), (5, 2)],
        None,
    ));
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        up(Tableau),
        up(Waste),
        stock_rest(),
    ];
    spec.rules = builds(
        [Tableau, Waste],
        Tableau,
        Link {
            rank: RankStep::DescendingWrap,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Waste],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::SharedFoundationBase,
    ));
    checked(spec)
}

pub fn eagle_wing() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau, Waste};
    let mut spec = game(EAGLE_WING, "Eagle Wing", 1);
    spec.zones = supply((0, 0), (1, 0));
    spec.zones
        .extend(homes([(3, 0), (4, 0), (5, 0), (6, 0)], true));
    spec.zones
        .push(ZoneSpec::new("reserve", Reserve, Layout::Pile, (4, 1)).manual_last_reveal());
    spec.zones.extend(piles(
        Tableau,
        "wing",
        [
            (0, 2),
            (1, 2),
            (2, 1),
            (3, 1),
            (5, 1),
            (6, 1),
            (7, 2),
            (8, 2),
        ],
        Some(3),
    ));
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        DealStep::BatchEach {
            role: Reserve,
            count: 13,
            face_up: false,
        },
        up(Tableau),
        up(Waste),
        stock_rest(),
    ];
    spec.rules = builds(
        [Tableau, Waste, Reserve],
        Tableau,
        suited(RankStep::DescendingWrap),
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Waste, Reserve],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::SharedFoundationBase,
    ));
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(2),
    });
    spec.refill = Some(RefillRule {
        from: Reserve,
        to: Tableau,
        fallback: None,
    });
    checked(spec)
}

pub fn auld_lang_syne() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau};
    let mut spec = game(AULD_LANG_SYNE, "Auld Lang Syne", 1);
    spec.zones = vec![ZoneSpec::new("stock", Stock, Layout::Pile, (1, 0))];
    spec.zones
        .extend(homes([(3, 0), (4, 0), (5, 0), (6, 0)], false));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        [(3, 1), (4, 1), (5, 1), (6, 1)],
        None,
    ));
    spec.deal = vec![aces_home(false), up(Tableau), stock_rest()];
    spec.rules = builds(
        [Tableau],
        Foundation,
        Link {
            rank: RankStep::Ascending,
            ..ANY
        },
        EmptyAccepts::Rank(Rank::Ace),
    );
    spec.stock = None;
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
    });
    checked(spec)
}

fn game(id: &str, title: &str, decks: u8) -> GameSpec {
    GameSpec {
        id: GameId::new(id),
        title: title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks,
        run_suits: None,
        zones: Vec::new(),
        deal: Vec::new(),
        rules: Vec::new(),
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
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

fn checked(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate()
        .expect("built-in supply game rules are valid");
    Arc::new(spec)
}

fn supply(stock: (u8, u8), waste: (u8, u8)) -> Vec<ZoneSpec> {
    vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, stock),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, waste),
    ]
}

fn homes(grid: impl IntoIterator<Item = (u8, u8)>, fixed: bool) -> impl Iterator<Item = ZoneSpec> {
    grid.into_iter().enumerate().map(move |(i, grid)| {
        let home = ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            grid,
        )
        .capacity(13);
        if fixed {
            home.fixed_suit(Suit::ALL[i % 4])
        } else {
            home
        }
    })
}

fn piles(
    role: ZoneRole,
    name: &'static str,
    grid: impl IntoIterator<Item = (u8, u8)>,
    capacity: Option<u8>,
) -> impl Iterator<Item = ZoneSpec> {
    grid.into_iter().enumerate().map(move |(i, grid)| {
        let layout = if role == ZoneRole::Tableau {
            Layout::FanDown
        } else {
            Layout::Pile
        };
        let pile = ZoneSpec::new(format!("{name}{}", i + 1), role, layout, grid);
        if let Some(cap) = capacity {
            pile.capacity(cap)
        } else {
            pile
        }
    })
}

fn builds<const N: usize>(
    sources: [ZoneRole; N],
    to: ZoneRole,
    onto: Link,
    empty: EmptyAccepts,
) -> Vec<MoveRule> {
    sources
        .into_iter()
        .map(|from| MoveRule {
            from,
            to,
            max_run: MaxRun::One,
            run: ANY,
            onto,
            empty,
        })
        .collect()
}

const fn suited(rank: RankStep) -> Link {
    Link {
        rank,
        suit: SuitRule::Same,
        ..ANY
    }
}

const fn up(role: ZoneRole) -> DealStep {
    DealStep::OneEach {
        role,
        face_up: true,
    }
}

const fn aces_home(fixed: bool) -> DealStep {
    if fixed {
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        }
    } else {
        DealStep::RankToUnsuitedPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        }
    }
}

const fn stock_rest() -> DealStep {
    DealStep::Rest {
        role: ZoneRole::Stock,
        face_up: false,
    }
}

pub const BOARD_PATIENCE: &str = "board-patience";

pub fn board_patience() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = game(BOARD_PATIENCE, "Board Patience", 1);
    spec.stock = None;
    spec.zones.extend(homes((3..7).map(|x| (x, 0)), true));
    spec.zones
        .extend(piles(Tableau, "tableau", (0..10).map(|x| (x, 1)), None));
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        DealStep::Heights {
            role: Tableau,
            heights: [vec![6], vec![5; 9]].concat(),
            face_up_tail: 6,
        },
    ];
    spec.rules = builds(
        [Tableau, Foundation],
        Tableau,
        Link {
            rank: RankStep::AdjacentWrap,
            colour: ColourRule::Alternating,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::InitialFoundationBase,
    ));
    checked(spec)
}

pub const CASTLE_OF_INDOLENCE: &str = "castle-of-indolence";

pub fn castle_of_indolence() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = game(CASTLE_OF_INDOLENCE, "Castle of Indolence", 2);
    spec.stock = None;
    spec.zones.extend(homes((0..8).map(|x| (x, 0)), false));
    spec.zones
        .extend(piles(Reserve, "reserve", (0..4).map(|x| (x, 1)), None));
    spec.zones
        .extend(piles(Tableau, "tableau", (0..8).map(|x| (x, 2)), None));
    spec.deal = vec![
        DealStep::Heights {
            role: Reserve,
            heights: vec![13; 4],
            face_up_tail: 13,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![7, 7, 7, 7, 6, 6, 6, 6],
            face_up_tail: 7,
        },
    ];
    spec.rules = builds(
        [Tableau, Reserve],
        Tableau,
        Link {
            rank: RankStep::Descending,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Reserve],
        Foundation,
        Link {
            rank: RankStep::Ascending,
            ..ANY
        },
        EmptyAccepts::Rank(Rank::Ace),
    ));
    checked(spec)
}

pub const FOUR_SEASONS: &str = "four-seasons";

pub fn four_seasons() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let mut spec = game(FOUR_SEASONS, "Four Seasons", 1);
    spec.zones = supply((3, 0), (4, 0));
    spec.zones
        .extend(homes([(2, 1), (6, 1), (2, 3), (6, 3)], true));
    spec.zones.extend(
        piles(
            Tableau,
            "tableau",
            [(4, 1), (3, 2), (4, 2), (5, 2), (4, 3)],
            None,
        )
        .map(|mut zone| {
            zone.layout = Layout::Pile;
            zone
        }),
    );
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        up(Tableau),
        up(Waste),
        stock_rest(),
    ];
    spec.rules = builds(
        [Tableau, Waste],
        Tableau,
        Link {
            rank: RankStep::DescendingWrap,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Waste],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::InitialFoundationBase,
    ));
    checked(spec)
}
