use std::sync::Arc;

use super::builders::interchange_family;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Grid, Metadata, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, RankStep, SuitRule};

pub const ALTERNATIONS: &str = "alternations";

pub fn alternations() -> Arc<GameSpec> {
    interchange_family(
        ALTERNATIONS,
        "Alternations",
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        EmptyAccepts::Any,
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(ALTERNATIONS, alternations, Metadata {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
        ..DesktopProfile::DEFAULT
    },
    name: "Alternations",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build eight foundations from two decks and seven partly hidden columns.",
        layout: "Seven columns receive seven cards each. Cards two, four and six are face down. The other 55 cards form the stock.",
        stock: "Draw one card at a time onto the waste. There is no redeal.",
        tip: "Free a hidden card by clearing the visible cards above it.",
        objective: "Build eight foundations from Ace through King, two in each suit.",
        moves: &[
            "Build down in alternating colours. Move an exposed descending run in alternating colours.",
            "Any card or valid run can fill an empty column.",
            "Play only the top of the waste. Cards sent to the foundations stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating facing", "no redeal"],
    navigation: Navigation::Piles,
});
