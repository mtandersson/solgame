use crate::games::prelude::*;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("panopticon", "Panopticon", None);

pub fn panopticon() -> Arc<GameSpec> {
    Table {
        cells: 4,
        ..Table::russian(1, [5, 4, 3, 2, 2, 3, 4, 5].map(|open| (6, open)).into())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, panopticon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Eight columns that hide most in the middle, and four full cells.",
        layout: "Eight columns of six cards. The outer two hide one card, and each column nearer the middle hides one more, up to four. The four cells hold the last four cards.",
        tip: "The cells start full. Find places for their cards early, and keep one cell free after that.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "same suit", "filled cells"],
    navigation: Navigation::Piles,
});
