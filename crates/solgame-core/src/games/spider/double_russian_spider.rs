use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-russian-spider", "Double Russian Spider", None);

pub fn double_russian_spider() -> Arc<GameSpec> {
    Table::scorpion(
        2,
        [vec![(5, 5)], (7..=15).map(|height| (height, 6)).collect()].concat(),
    )
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_russian_spider, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Double Russian where only whole suits go home.",
        layout: "The first column holds five open cards. The other nine hold seven to fifteen cards, each with its last six open.",
        tip: "Any open card can move with all that lies on it. Use that to reach the hidden cards on the right.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "unordered groups", "same suit", "whole runs"],
    navigation: Navigation::Piles,
});
