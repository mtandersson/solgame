use std::sync::Arc;

use super::builders::interchange_family;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alternations", "Alternations", None);
pub const ALTERNATIONS: &str = IDENTITY.key;

pub fn alternations() -> Arc<GameSpec> {
    interchange_family(
        IDENTITY,
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        EmptyAccepts::Any,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alternations, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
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
