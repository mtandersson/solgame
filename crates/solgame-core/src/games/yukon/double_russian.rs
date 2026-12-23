use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-russian", "Double Russian", None);

pub fn double_russian() -> Arc<GameSpec> {
    Table::russian(
        2,
        [vec![(5, 5)], (7..=15).map(|height| (height, 6)).collect()].concat(),
    )
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_russian, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Russian Solitaire with two decks and ten columns.",
        layout: "The first column holds five open cards. The other nine hold seven to fifteen cards, each with its last six open.",
        tip: "The columns on the right hide up to nine cards. Start there while you have many moves.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "unordered groups", "same suit"],
    navigation: Navigation::Piles,
});
