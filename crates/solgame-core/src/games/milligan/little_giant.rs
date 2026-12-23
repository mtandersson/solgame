use std::sync::Arc;

use super::builders::single_cards;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-giant", "Little Giant", None);

pub fn little_giant() -> Arc<GameSpec> {
    single_cards(1, 6, EmptyAccepts::Any).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    little_giant,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Giant with one deck and six columns.",
            layout: "Six columns start with one open card each. The other 46 cards are the stock.",
            tip: "The last deal reaches only the first four columns, so build on the other two.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["one deck", "stock rows", "no redeal"],
        navigation: Navigation::Piles,
    },
);
