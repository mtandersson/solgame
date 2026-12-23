use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-forty", "Little Forty", None);

pub fn little_forty() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Limited(2),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, little_forty, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::WideStock(10)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Any suit will do, with three walks through the stock.",
        layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. The waste can be turned over twice.",
        tip: "Almost everything fits, so keep an eye on which low cards you bury.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move an ordered run as one, whatever its suits.",
            "An empty column takes any single card or movable run.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw three", "two redeals"],
    navigation: Navigation::Piles,
});
