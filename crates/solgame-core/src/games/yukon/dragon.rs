use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dragon", "Dragon", None);

pub fn dragon() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        ..Table::russian(
            1,
            vec![(8, 8), (8, 7), (8, 6), (7, 4), (7, 3), (7, 2), (7, 1)],
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dragon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Same-suit building, with any card welcome in a gap.",
        layout: "Eight cards in each of the first three columns and seven in the others. The columns hide none, one, two, three, four, five and six cards.",
        tip: "Only one card fits on each card, so gaps do most of the work. Clear a column early.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "any card in gaps"],
    navigation: Navigation::Piles,
});
