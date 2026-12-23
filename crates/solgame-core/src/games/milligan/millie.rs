use std::sync::Arc;

use super::builders::single_cards;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("millie", "Millie", None);

pub fn millie() -> Arc<GameSpec> {
    single_cards(2, 8, EmptyAccepts::Any).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    millie,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Giant without a way back from the foundations.",
            layout:
                "Eight columns start with one open card each. The other 96 cards are the stock.",
            tip: "Keep a low card in the columns if a run may still need it.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "stock rows", "no redeal"],
        navigation: Navigation::Piles,
    },
);
