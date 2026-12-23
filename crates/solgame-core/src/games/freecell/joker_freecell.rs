use std::sync::Arc;

use super::classic::freecell;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::jokers::with_jokers;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("joker-freecell", "Joker FreeCell", None);

pub fn joker_freecell() -> Arc<GameSpec> {
    with_jokers(freecell(), IDENTITY, (8, 0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, joker_freecell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 430 }), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with two jokers that stand in for the cards you miss.",
        layout: "All 54 cards, two of them jokers, lie open in eight columns: six of seven cards and two of six. Four cells start empty.",
        tip: "A joker in a cell takes the place of another card. Leave it in a column where it can hold a run together, or set it aside.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["jokers", "open information", "temporary cells"],
    navigation: Navigation::Piles,
});
