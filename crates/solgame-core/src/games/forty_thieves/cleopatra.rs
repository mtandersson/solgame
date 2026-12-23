use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, Redeals, ZoneRole};
use crate::games::klondike::table::{Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cleopatra", "Cleopatra", None);

/// Columns of one to seven cards and back to one, every second card open and
/// the last one always. Dealt row by row.
fn pyramid() -> Vec<DealStep> {
    let heights = (1..=7).chain((1..7).rev());
    (0..7)
        .map(|row: u8| DealStep::OpenTails {
            role: ZoneRole::Tableau,
            columns: heights
                .clone()
                .map(|height: u8| match height.checked_sub(row + 1) {
                    Some(above) => (1, u8::from(above % 2 == 0)),
                    None => (0, 0),
                })
                .collect(),
        })
        .collect()
}

pub fn cleopatra() -> Arc<GameSpec> {
    Table {
        opening: pyramid(),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cleopatra, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "A pyramid where every second card is hidden.",
        layout: "Thirteen columns hold one to seven cards and then six down to one. From the last card up, every second card is hidden. The other 55 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Clear the columns at both ends first. They hold only one or two cards.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "An empty column takes any single card.",
            "Turn up any hidden card you uncover.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "pyramid", "thirteen columns"],
    navigation: Navigation::Piles,
});
