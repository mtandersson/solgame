use std::sync::Arc;

use super::table::{equal, Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, Redeals, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lanes", "Lanes", None);
pub const LANES: &str = IDENTITY.key;

pub fn lanes() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        max_run: MaxRun::OneWithEmptyBuffers,
        opening: [
            vec![DealStep::RankToSuitPiles {
                role: ZoneRole::Foundation,
                rank: Rank::Ace,
            }],
            equal(6, 3, 3),
        ]
        .concat(),
        ..Table::new(
            1,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lanes, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SixSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "The Aces are home already; steer the rest through six open lanes.",
        layout: "The four Aces start on the foundations. Six columns hold three open cards each, and the other 30 cards are the stock.",
        stock: "Draw one card at a time to the waste. There is no redeal.",
        tip: "Use gaps to hold cards back from the waste, since you see it only once.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "An empty column takes any card.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["aces home", "single cards", "single pass"],
    navigation: Navigation::Piles,
});
