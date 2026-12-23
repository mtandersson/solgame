use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Redeals, ZoneRole};
use crate::games::klondike::table::{Feed, Table};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("thieves-of-egypt", "Thieves of Egypt", None);

pub fn thieves_of_egypt() -> Arc<GameSpec> {
    Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![1, 3, 5, 7, 9, 10, 8, 6, 4, 2],
            face_up_tail: 10,
        }],
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thieves_of_egypt, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "An open pyramid of ten columns.",
        layout: "Ten open columns hold 1, 3, 5, 7, 9, 10, 8, 6, 4 and 2 cards. The other 49 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "The short columns at the edges empty first. Have a King ready for each.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down in alternating colours.",
            "Move an ordered run of alternating colours as one.",
            "Only a King, or a run it leads, starts an empty column.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "pyramid", "kings only"],
    navigation: Navigation::Piles,
});
