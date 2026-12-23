use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, homes_first, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fortunes-favor", "Fortune’s Favor", None);

pub fn fortunes_favor() -> Arc<GameSpec> {
    Table {
        opening: homes_first(Rank::Ace, 1, equal(12, 1, 1)),
        refill: true,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fortunes_favor, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "A gentle one-deck patience with twelve columns that never stay empty.",
        layout: "The four Aces start the foundations. Twelve columns hold one open card each, and the other 36 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "A gap brings the next card into play, so clear single cards whenever you can.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move single cards only, never a run.",
            "An empty column takes the top of the waste at once, or of the stock if there is no waste. When both have run out, any single card fits.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["one deck", "aces dealt", "automatic refill"],
    navigation: Navigation::Piles,
});
