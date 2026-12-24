use std::sync::Arc;

use super::table::{Finish, Table, ALTERNATING, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealRowRule, DealRowWidth, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fair-maids", "Fair Maids", None);

pub fn fair_maids() -> Arc<GameSpec> {
    Table {
        run: ALTERNATING,
        finish: Finish::Runs(ALTERNATING),
        rows: Some(DealRowRule {
            width: DealRowWidth::OccupiedOnly,
            per_pile: 1,
            redeals: 0,
            ..ROWS
        }),
        ..Table::spider(1, vec![(4, 1); 7])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fair_maids, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "A small Spider where runs of alternating colours move and go home.",
        layout: "Seven columns of four cards, only the last one open. The other 24 cards are the stock.",
        tip: "Keep a column empty when you deal. It is still free afterwards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["alternating colours", "one deck", "stock rows"],
    navigation: Navigation::Piles,
});
