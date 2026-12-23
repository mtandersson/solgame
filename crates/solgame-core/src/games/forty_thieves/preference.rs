use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, homes_first, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("preference", "Preference", None);

pub fn preference() -> Arc<GameSpec> {
    Table {
        opening: homes_first(Rank::Ace, 1, equal(8, 1, 1)),
        refill: true,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, preference, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Fortune’s Favor with only eight columns.",
        layout: "The four Aces start the foundations. Eight columns hold one open card each, and the other 40 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Look at the top of the waste before you empty a column. That card lands there.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move single cards only, never a run.",
            "An empty column takes the top of the waste at once, or of the stock if there is no waste. When both have run out, any single card fits.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["one deck", "aces dealt", "automatic refill"],
    navigation: Navigation::Piles,
});
