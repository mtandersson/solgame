use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lady-palk", "Lady Palk", None);

pub fn lady_palk() -> Arc<GameSpec> {
    Table {
        opening: equal(8, 4, 4),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    lady_palk,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Runs of any suit move as one, but gaps are for Kings.",
            layout: "Eight columns hold four open cards each. The other 72 cards are the stock.",
            stock:
                "Draw one card at a time to the waste and play its top card. There is no redeal.",
            tip: "Do not empty a column before you have a King to put there.",
            objective: "Build eight suited foundations from Ace through King, two in each suit.",
            moves: &[
                "Build columns down one rank at a time, whatever the suits.",
                "Move an ordered run as one, whatever its suits.",
                "Only a King, or a run it leads, starts an empty column.",
                "Play top cards and the top of the waste to the foundations. Cards stay there.",
            ],
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "kings only", "single pass"],
        navigation: Navigation::Piles,
    },
);
