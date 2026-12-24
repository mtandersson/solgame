//! Four foundations of one suit each that follow each other's ranks, and cards
//! that wait for them without any building.

use std::sync::Arc;

use crate::engine::registry::{BoardProfile, BuiltinIdentity, DesktopProfile, Grid};
use crate::engine::*;

use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

pub(super) const BOARD: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Large),
    ..DesktopProfile::DEFAULT
};

const SUITED: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Same,
};
const ANY: Link = Link {
    suit: SuitRule::Any,
    ..SUITED
};

/// Where the cards that are not in the columns wait.
#[derive(Clone, Copy)]
pub(super) enum Supply {
    /// A waste that can be turned over without limit, this many cards at a time.
    Waste(u8),
    /// This many single open cards that can all be played.
    Open(u8),
}

pub(super) struct Table {
    pub(super) order: HomeOrder,
    /// Whether the first foundation is dealt a card, which sets the first rank.
    pub(super) started: bool,
    pub(super) columns: u8,
    /// Cards in each column, and how many of them are open.
    pub(super) cards: (u8, u8),
    pub(super) supply: Supply,
    pub(super) cells: u8,
}

fn piles(
    role: ZoneRole,
    name: &str,
    count: u8,
    layout: Layout,
    row: u8,
) -> impl Iterator<Item = ZoneSpec> + '_ {
    (0..count).map(move |i| ZoneSpec::new(format!("{name}{}", i + 1), role, layout, (i, row)))
}

fn one(from: ZoneRole, to: ZoneRole, onto: Link, empty: EmptyAccepts) -> MoveRule {
    MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: ANY,
        onto,
        empty,
    }
}

impl Table {
    pub(super) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        let mut zones = Vec::new();
        let mut deal = Vec::new();
        let mut sources = Vec::new();
        let mut stock = None;
        if self.started {
            deal.push(DealStep::Heights {
                role: Foundation,
                heights: vec![1, 0, 0, 0],
                face_up_tail: 1,
            });
        }
        if self.columns > 0 {
            sources.push(Tableau);
            deal.push(DealStep::Heights {
                role: Tableau,
                heights: vec![self.cards.0; self.columns.into()],
                face_up_tail: self.cards.1,
            });
        }
        match self.supply {
            Supply::Waste(draw) => {
                zones.push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
                zones.push(ZoneSpec::new("waste", Waste, Layout::Pile, (1, 0)));
                sources.push(Waste);
                stock = Some(StockPolicy {
                    draw,
                    redeals: Redeals::Unlimited,
                });
                deal.push(DealStep::Rest {
                    role: Stock,
                    face_up: false,
                });
            }
            Supply::Open(count) => {
                zones.extend(
                    piles(Reserve, "reserve", count, Layout::Pile, 0).map(|zone| zone.capacity(1)),
                );
                sources.push(Reserve);
                deal.push(DealStep::OneEach {
                    role: Reserve,
                    face_up: true,
                });
            }
        }
        zones.extend(piles(Cell, "cell", self.cells, Layout::Pile, 0).map(|cell| cell.capacity(1)));
        zones.extend(piles(Tableau, "tableau", self.columns, Layout::FanDown, 1));
        // Every card of a foundation matters to the others, so they all show.
        zones.extend(
            piles(Foundation, "foundation", 4, Layout::FanDown, 1).map(|home| home.capacity(13)),
        );
        let first = if self.started {
            EmptyAccepts::FoundationBase
        } else {
            EmptyAccepts::Any
        };
        let mut rules = Vec::new();
        if self.cells > 0 {
            rules.push(one(Tableau, Cell, ANY, EmptyAccepts::Any));
            sources.push(Cell);
        }
        rules.extend(
            sources
                .into_iter()
                .map(|from| one(from, Foundation, SUITED, first)),
        );
        let spec = GameSpec {
            id: GameId::new(identity.key),
            title: identity.title.into(),
            rules_revision: 1,
            shuffle_revision: 1,
            decks: 1,
            run_suits: None,
            zones,
            deal,
            rules,
            stock,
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
            home_order: Some(self.order),
            flip_exposed: self.cards.1 < self.cards.0,
            win: WinRule::AllCardsIn(Foundation),
        };
        spec.validate().expect("built-in spec is valid");
        Arc::new(spec)
    }
}

/// Osmosis: four columns of four cards beside the foundations.
pub(super) const fn osmosis(order: HomeOrder, open: u8, supply: Supply) -> Table {
    Table {
        order,
        started: true,
        columns: 4,
        cards: (4, open),
        supply,
        cells: 0,
    }
}

/// Genesis: thirteen columns and as many single cards, all open.
pub(super) const fn all_open(cells: u8) -> Table {
    Table {
        order: HomeOrder::AllAlike,
        started: false,
        columns: 13,
        cards: (3, 3),
        supply: Supply::Open(13),
        cells,
    }
}
