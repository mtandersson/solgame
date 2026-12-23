use std::sync::Arc;

use super::table::{columns_then_cells, Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-on", "Eight On", None);
pub const EIGHT_ON: &str = IDENTITY.key;

pub fn eight_on() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    Table {
        build: SAME_SUIT,
        deal: [
            vec![DealStep::RanksToPiles {
                role: Tableau,
                ranks: vec![Rank::Ace; 4],
            }],
            columns_then_cells(vec![5; 8]),
        ]
        .concat(),
        ..Table::new(1, 8, 8)
    }
    .kings_only()
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_on, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Eight Off with every cell taken and the Aces at the bottom.",
        layout: "The first four columns hold six open cards with an Ace at the bottom, the other four hold five. The last eight cards fill all eight cells.",
        tip: "With no free cell, your first moves must come from cards that already fit in suit.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same suit", "filled cells", "buried aces"],
    navigation: Navigation::Piles,
});
