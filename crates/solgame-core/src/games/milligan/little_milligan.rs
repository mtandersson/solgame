use std::sync::Arc;

use super::builders::single_cards;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::KINGS_ONLY;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-milligan", "Little Milligan", None);

pub fn little_milligan() -> Arc<GameSpec> {
    single_cards(1, 7, KINGS_ONLY).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    little_milligan,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "A short and strict Miss Milligan with one deck.",
            layout:
                "Seven columns start with one open card each. The other 45 cards are the stock.",
            tip: "Empty a column only when a King is ready, or let the next deal fill it.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["one deck", "stock rows", "no redeal"],
        navigation: Navigation::Piles,
    },
);
