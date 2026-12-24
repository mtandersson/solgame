use super::builders::single_cards;
use crate::games::klondike::table::{equal, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("titan", "Titan", None);

pub fn titan() -> Arc<GameSpec> {
    Table {
        opening: equal(8, 3, 3),
        takeback: true,
        ..single_cards(2, 8, EmptyAccepts::Any)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    titan,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Giant with three cards in each column from the start.",
            layout:
                "Eight columns start with three open cards each. The other 80 cards are the stock.",
            tip: "Sort the opening cards as far as you can before the first deal.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "stock rows", "no redeal"],
        navigation: Navigation::Piles,
    },
);
