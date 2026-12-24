use super::table::{Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rachel", "Rachel", None);

pub fn rachel() -> Arc<GameSpec> {
    Table {
        run: ANY_SUIT,
        waste: true,
        ..Table::spider(1, vec![(1, 1); 6])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rachel, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Six single cards, a waste, and runs that move whatever their suits.",
        layout: "Six columns of one open card. The other 46 cards are the stock.",
        tip: "Mixed runs are easy to build and move, so the work is in sorting them. Keep a gap for that.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["waste pile", "mixed runs", "no redeal"],
    navigation: Navigation::Piles,
});
