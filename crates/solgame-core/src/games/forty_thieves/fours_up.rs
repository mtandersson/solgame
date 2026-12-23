use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, homes_first, Feed, Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fours-up", "Fours Up", None);

pub fn fours_up() -> Arc<GameSpec> {
    Table {
        opening: homes_first(Rank::Four, 2, equal(6, 1, 1)),
        base: Rank::Four,
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fours_up, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Six columns, any suit, and foundations that begin with Fours.",
        layout: "The eight Fours start the foundations. Six columns hold one open card each, and the other 90 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Threes go home last, so do not leave a Five under one.",
        objective: "Build eight suited foundations up from Four to Three, two in each suit. The Ace follows the King.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move an ordered run as one, whatever its suits.",
            "An empty column takes any single card or movable run.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "fours dealt", "six columns"],
    navigation: Navigation::Piles,
});
