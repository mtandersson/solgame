use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ten-across", "Ten Across", None);

pub fn ten_across() -> Arc<GameSpec> {
    Table {
        cells: 2,
        ..Table::russian(
            1,
            [5, 4, 3, 2, 1, 1, 2, 3, 4, 5].map(|open| (5, open)).into(),
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ten_across, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Ten short columns that hide most in the middle.",
        layout: "Ten columns of five cards. The outer two are open, and each column nearer the middle hides one card more, up to four. The two cells hold the last two cards.",
        stock: "All cards are dealt; there is no stock.",
        tip: "The cells start full. Find a place for one of their cards first.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "Each cell holds one card. Put any top card in an empty cell.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["ten columns", "same suit", "filled cells"],
    navigation: Navigation::Piles,
});
