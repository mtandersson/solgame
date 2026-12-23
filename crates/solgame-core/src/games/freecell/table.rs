//! One recipe for the FreeCell relatives that differ only in size, build rules
//! and what an empty column takes.

use std::sync::Arc;

use super::cell_builders::{cell, common, finish, homes, routes, UP_SUITED};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

use ZoneRole::{Cell, Tableau};

pub(super) const ALTERNATING: Link = Link {
    rank: RankStep::Descending,
    colour: ColourRule::Alternating,
    suit: SuitRule::Any,
};
pub(super) const SAME_SUIT: Link = Link {
    colour: ColourRule::Any,
    suit: SuitRule::Same,
    ..ALTERNATING
};
pub(super) const OTHER_SUIT: Link = Link {
    suit: SuitRule::Different,
    ..SAME_SUIT
};

/// Widest top row that still leaves the cards side by side.
const ROW: u8 = 11;

pub(super) struct Table {
    pub(super) decks: u8,
    pub(super) columns: u8,
    pub(super) cells: u8,
    pub(super) homes: u8,
    /// How the deck is dealt; every card is open.
    pub(super) deal: Vec<DealStep>,
    /// What a card may be built on, and which cards move together.
    pub(super) build: Link,
    pub(super) max_run: MaxRun,
    pub(super) empty: EmptyAccepts,
    pub(super) home_link: Link,
    pub(super) home_empty: EmptyAccepts,
}

/// Fill the columns from left to right, row by row, until the deck runs out.
pub(super) const ALL_TO_COLUMNS: DealStep = DealStep::RoundRobin {
    role: Tableau,
    face_up: true,
};

/// Open columns of these heights, with the rest of the deck in the cells.
pub(super) fn columns_then_cells(heights: Vec<u8>) -> Vec<DealStep> {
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
    pub(super) fn new(decks: u8, columns: u8, cells: u8) -> Self {
        Self {
            decks,
            columns,
            cells,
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
    pub(super) fn kings_only(self) -> Self {
        Self {
            max_run: MaxRun::FreeCellsOnly,
            empty: EmptyAccepts::Rank(Rank::King),
            ..self
        }
    }

    pub(super) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        finish(self.spec(identity))
    }

    /// The unvalidated spec, for games with one more rule of their own.
    pub(super) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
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
        let offset = if stacked { 0 } else { self.cells };
        spec.zones.extend(homes(
            self.homes,
            self.homes.is_multiple_of(4),
            capacity,
            offset,
        ));
        spec.deal = self.deal;
        spec.rules = routes(self.empty, false, self.home_link, self.home_empty);
        for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
            rule.onto = self.build;
            rule.run = self.build;
            if rule.from == Tableau {
                rule.max_run = self.max_run;
            }
        }
        spec
    }
}

/// Homes that go on from King to Ace.
pub(super) const UP_SUITED_WRAP: Link = Link {
    rank: RankStep::AscendingWrap,
    ..UP_SUITED
};
