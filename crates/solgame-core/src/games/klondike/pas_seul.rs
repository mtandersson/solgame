use std::sync::Arc;

use super::table::{equal, Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pas-seul", "Pas Seul", None);
pub const PAS_SEUL: &str = IDENTITY.key;

pub fn pas_seul() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        opening: equal(6, 3, 1),
        takeback: true,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pas_seul, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SixSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Six short columns and only one walk through the stock.",
        layout: "Six columns hold three cards each, the last one open. The other 34 cards are the stock.",
        stock: "Draw one card at a time to the waste. There is no redeal.",
        tip: "Gaps come easily here. Fill them with a card that lets the waste move on.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "An empty column takes any single card or movable run.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["six columns", "draw one", "single pass"],
    navigation: Navigation::Piles,
});
