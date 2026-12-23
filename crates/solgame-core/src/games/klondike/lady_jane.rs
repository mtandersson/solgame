use std::sync::Arc;

use super::table::{open_staircase, Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lady-jane", "Lady Jane", None);
pub const LADY_JANE: &str = IDENTITY.key;

pub fn lady_jane() -> Arc<GameSpec> {
    Table {
        onto: ANY_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lady_jane, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "An open table with generous building and suited runs.",
        layout: "Ten columns hold one to ten open cards. The other 49 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. The waste can be turned over once.",
        tip: "Nearly every card fits somewhere, so save your moves for joining cards of one suit.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build down one rank at a time in any suit.",
            "Move several cards together only if they are an ordered run of one suit.",
            "An empty column takes any single card or movable run.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "suited runs", "one redeal"],
    navigation: Navigation::Piles,
});
