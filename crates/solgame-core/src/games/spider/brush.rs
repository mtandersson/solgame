use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brush", "Brush", None);

pub fn brush() -> Arc<GameSpec> {
    Table {
        waste: true,
        ..Table::spider(2, vec![(4, 4); 10])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    brush,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Spider,
        rules: RuleText {
            summary: "Spider with a waste pile in place of the rows.",
            layout: "Ten columns of four open cards. The other 64 cards are the stock.",
            tip: "The stock never buries your columns. Empty one before you turn the first card.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["open tableau", "two decks", "waste pile", "no redeal"],
        navigation: Navigation::Piles,
    },
);
