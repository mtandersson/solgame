use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Redeals, ZoneRole};
use crate::games::klondike::table::{Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("single-interchange", "Single Interchange", None);

pub fn single_interchange() -> Arc<GameSpec> {
    Table {
        opening: (0..5)
            .map(|row| DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: row % 2 == 0,
            })
            .collect(),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        ..Table::new(
            1,
            5,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, single_interchange, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Five columns, one deck and as many redeals as you want.",
        layout: "Five columns hold five cards each. Every second card is hidden, and the last one is open. The other 27 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. You can turn the waste over as often as you like.",
        tip: "With five columns there is little room. Bring low cards home as soon as they show.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move an ordered run of one suit as one.",
            "Only a King, or a run it leads, starts an empty column.",
            "Turn up any hidden card you uncover.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["one deck", "alternating faces", "unlimited redeals"],
    navigation: Navigation::Piles,
});
