use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cassim", "Cassim", None);

pub fn cassim() -> Arc<GameSpec> {
    Table {
        opening: equal(7, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cassim, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Ali Baba with seven columns and endless redeals.",
        layout: "Seven columns hold four open cards each. The other 24 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. You can turn the waste over as often as you like.",
        tip: "When nothing on the table moves, go through the waste once more. A new order may open up.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move an ordered run of one suit as one.",
            "An empty column takes any single card or movable run.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["one deck", "suited runs", "unlimited redeals"],
    navigation: Navigation::Piles,
});
