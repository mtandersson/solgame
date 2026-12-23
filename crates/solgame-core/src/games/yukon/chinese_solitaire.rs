use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{Table, ALTERNATING, ROWS};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("chinese-solitaire", "Chinese Solitaire", None);

pub fn chinese_solitaire() -> Arc<GameSpec> {
    Table {
        onto: ALTERNATING,
        rows: Some(ROWS),
        ..Table::russian(
            1,
            vec![(7, 7), (7, 7), (7, 7), (7, 4), (7, 3), (7, 2), (7, 1)],
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chinese_solitaire, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon in a square, with three cards held back.",
        layout: "Seven columns of seven cards. The first three are open. The others hide three, four, five and six cards. Three cards are left as the stock.",
        stock: "The last three cards go onto the first three columns in one deal.",
        tip: "The last column hides the most. Clear the way to it while the open columns still give you moves.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the other colour.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "alternating colours", "single stock row"],
    navigation: Navigation::Piles,
});
