use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{Table, ALTERNATING, ROWS};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("chinese-solitaire", "Chinese Solitaire", None);

pub fn chinese_solitaire() -> Arc<GameSpec> {
    Table {
        onto: ALTERNATING,
        rows: Some(ROWS),
        ..Table::russian(
            1,
            vec![(7, 7), (7, 7), (7, 7), (7, 4), (7, 3), (7, 2), (7, 1)],
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chinese_solitaire, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon in a square, with three cards held back.",
        layout: "Seven columns of seven cards. The first three are open. The others hide three, four, five and six cards. Three cards are left as the stock.",
        tip: "The last column hides the most. Clear the way to it while the open columns still give you moves.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "alternating colours", "single stock row"],
    navigation: Navigation::Piles,
});
