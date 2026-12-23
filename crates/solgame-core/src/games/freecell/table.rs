//! One recipe for the FreeCell relatives that differ only in size, build rules
//! and what an empty column takes. Without cells it also covers the open castle
//! games, and those with a reserve that is never refilled.

use std::sync::Arc;

use super::cell_builders::{cell, common, finish, homes, routes, UP_SUITED};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

use ZoneRole::{Cell, Foundation, Reserve, Tableau};

pub(in crate::games) const ALTERNATING: Link = Link {
    rank: RankStep::Descending,
    colour: ColourRule::Alternating,
    suit: SuitRule::Any,
};
pub(in crate::games) const SAME_SUIT: Link = Link {
    colour: ColourRule::Any,
    suit: SuitRule::Same,
    ..ALTERNATING
};
pub(in crate::games) const ANY_SUIT: Link = Link {
    suit: SuitRule::Any,
    ..SAME_SUIT
};
pub(in crate::games) const OTHER_SUIT: Link = Link {
    suit: SuitRule::Different,
    ..SAME_SUIT
};

/// Widest top row that still leaves the cards side by side.
const ROW: u8 = 11;

pub(in crate::games) struct Table {
    pub(in crate::games) decks: u8,
    pub(in crate::games) columns: u8,
    pub(in crate::games) cells: u8,
    /// Open cards that can be played but not put back.
    pub(in crate::games) reserves: u8,
    pub(in crate::games) homes: u8,
    /// How the deck is dealt.
    pub(in crate::games) deal: Vec<DealStep>,
    /// What a card may be built on, and which cards move together.
    pub(in crate::games) build: Link,
    pub(in crate::games) max_run: MaxRun,
    pub(in crate::games) empty: EmptyAccepts,
    pub(in crate::games) home_link: Link,
    pub(in crate::games) home_empty: EmptyAccepts,
}

/// Fill the columns from left to right, row by row, until the deck runs out.
pub(in crate::games) const ALL_TO_COLUMNS: DealStep = DealStep::RoundRobin {
    role: Tableau,
    face_up: true,
};

/// Open columns of these heights, with the rest of the deck in the cells.
pub(in crate::games) fn columns_then_cells(heights: Vec<u8>) -> Vec<DealStep> {
    let face_up_tail = heights.iter().copied().max().unwrap_or(0);
    vec![
        DealStep::Heights {
            role: Tableau,
            heights,
            face_up_tail,
        },
        DealStep::RoundRobin {
            role: Cell,
            face_up: true,
        },
    ]
}

impl Table {
    /// FreeCell with this many columns and cells.
    pub(in crate::games) fn new(decks: u8, columns: u8, cells: u8) -> Self {
        Self {
            decks,
            columns,
            cells,
            reserves: 0,
            homes: 4 * decks,
            deal: vec![ALL_TO_COLUMNS],
            build: ALTERNATING,
            max_run: MaxRun::FreeCells,
            empty: EmptyAccepts::Any,
            home_link: UP_SUITED,
            home_empty: EmptyAccepts::Rank(Rank::Ace),
        }
    }

    /// Only Kings start a column, so spare columns do not help to carry a run.
    pub(in crate::games) fn kings_only(self) -> Self {
        Self {
            max_run: MaxRun::FreeCellsOnly,
            empty: EmptyAccepts::Rank(Rank::King),
            ..self
        }
    }

    pub(in crate::games) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        finish(self.spec(identity))
    }

    /// The unvalidated spec, for games with one more rule of their own.
    pub(in crate::games) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
        let mut spec = common(identity, self.decks, self.columns);
        // Wider tables use the large board, which makes its own rows.
        let stacked = self.columns <= ROW && self.cells + self.homes > ROW;
        if stacked {
            for column in &mut spec.zones {
                column.grid.1 = 2;
            }
        }
        spec.zones.extend((0..self.cells).map(|i| {
            let mut zone = cell(i, false);
            zone.grid.1 = u8::from(stacked);
            zone
        }));
        let capacity = 52 / 4 * (4 * self.decks / self.homes).max(1);
        let offset = if stacked {
            0
        } else if self.cells == 0 {
            self.columns.saturating_sub(self.homes)
        } else {
            self.cells
        };
        spec.zones.extend(homes(
            self.homes,
            self.homes.is_multiple_of(4),
            capacity,
            offset,
        ));
        if self.reserves > 0 {
            self.add_reserves(&mut spec);
        }
        spec.deal = self.deal;
        spec.rules = routes(self.empty, false, self.home_link, self.home_empty);
        for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
            rule.onto = self.build;
            rule.run = self.build;
            if rule.from == Tableau {
                rule.max_run = self.max_run;
            }
        }
        if self.reserves > 0 {
            let exits: Vec<_> = spec
                .rules
                .iter()
                .filter(|rule| rule.from == Cell)
                .map(|rule| MoveRule {
                    from: Reserve,
                    ..*rule
                })
                .collect();
            spec.rules.extend(exits);
        }
        if self.cells == 0 {
            spec.rules
                .retain(|rule| rule.from != Cell && rule.to != Cell);
        }
        spec
    }

    /// Rows of seven reserve cards, with the homes at the end of the last row.
    fn add_reserves(&self, spec: &mut GameSpec) {
        const ACROSS: u8 = 7;
        let rows = self.reserves.div_ceil(ACROSS);
        let (mut cells, mut homes) = (0, 0);
        for zone in &mut spec.zones {
            match zone.role {
                Cell => {
                    zone.grid = (ROW - self.cells + cells, 0);
                    cells += 1;
                }
                Foundation => {
                    zone.grid = (ACROSS + homes, rows - 1);
                    homes += 1;
                }
                // The large board makes its own rows.
                _ if self.columns <= ROW => zone.grid.1 = rows,
                _ => {}
            }
        }
        spec.zones.extend((0..self.reserves).map(|i| {
            ZoneSpec::new(
                format!("reserve{}", i + 1),
                Reserve,
                Layout::Pile,
                (i % ACROSS, i / ACROSS),
            )
            .capacity(1)
        }));
    }
}

/// Homes that go on from King to Ace.
pub(in crate::games) const UP_SUITED_WRAP: Link = Link {
    rank: RankStep::AscendingWrap,
    ..UP_SUITED
};
