use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("courtyard", "Courtyard", None);

pub fn courtyard() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 1, 1),
        refill: true,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, courtyard, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Busy Aces where every gap fills itself.",
        layout: "Twelve columns hold one open card each. The other 92 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "You cannot save an empty column, so make each one bring in a card you can use.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move single cards only, never a run.",
            "An empty column takes the top of the waste at once, or of the stock if there is no waste. When both have run out, any single card fits.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "twelve columns", "automatic refill"],
    navigation: Navigation::Piles,
});
