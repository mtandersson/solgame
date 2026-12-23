use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Redeals, ZoneRole};
use crate::games::klondike::table::{Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("unlimited", "Unlimited", None);

pub fn unlimited() -> Arc<GameSpec> {
    Table {
        opening: (0..7)
            .map(|row| DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: row % 2 == 0,
            })
            .collect(),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        ..Table::new(
            2,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, unlimited, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Same-suit building with hidden cards in every other row and endless redeals.",
        layout: "Seven columns hold seven cards each. Every second card is hidden, and the last one is open. The other 55 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. You can turn the waste over as often as you like.",
        tip: "The stock always comes back, so work on the hidden cards first.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move an ordered run of one suit as one.",
            "Only a King, or a run it leads, starts an empty column.",
            "Turn up any hidden card you uncover.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating faces", "unlimited redeals"],
    navigation: Navigation::Piles,
});
