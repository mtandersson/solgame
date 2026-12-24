use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Layout, ZoneRole};
use crate::games::spider::table::{checked, Table, ROWS};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("short-tail", "Short Tail", None);

pub fn short_tail() -> Arc<GameSpec> {
    let mut spec = Table {
        cells: 1,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(1, 1); 8])
    }
    .spec(IDENTITY);
    for zone in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Cell)
    {
        // Beside the eight columns.
        zone.grid = (8, 1);
        zone.layout = Layout::FanDown;
        zone.capacity = Some(104);
    }
    let cell = spec.deal.iter_mut().find(|step| {
        matches!(
            step,
            DealStep::RoundRobin {
                role: ZoneRole::Cell,
                ..
            }
        )
    });
    *cell.expect("the cell gets cards") = DealStep::BatchEach {
        role: ZoneRole::Cell,
        count: 2,
        face_up: true,
    };
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, short_tail, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Eight single cards and one cell that holds any number of cards.",
        layout: "Eight columns of one open card. The cell starts with two open cards, and the other 94 cards are the stock.",
        tip: "The cell gives its cards back in reverse order. Lay cards there that you need late.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "one deep cell", "stock rows"],
    navigation: Navigation::Piles,
});
