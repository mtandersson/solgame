use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gold-mine", "Gold Mine", None);
pub const GOLD_MINE: &str = IDENTITY.key;

pub fn gold_mine() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        opening: Vec::new(),
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gold_mine, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Start with a bare table and dig everything out of the stock.",
        layout: "Seven columns start empty. All 52 cards are in the stock.",
        stock: "Turn up to three cards to the waste and play the top one. There is no redeal.",
        tip: "Do not fill all the columns at once. The first gap you give away is hard to win back.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "An empty column takes any single card or movable run.",
            "Carry an ordered open run as one.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["empty tableau", "draw three", "single pass"],
    navigation: Navigation::Piles,
});
