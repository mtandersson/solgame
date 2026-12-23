use std::sync::Arc;

use super::builders::interchange_family;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("interchange", "Interchange", None);
pub const INTERCHANGE: &str = IDENTITY.key;

pub fn interchange() -> Arc<GameSpec> {
    interchange_family(
        IDENTITY,
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        EmptyAccepts::Rank(Rank::King),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, interchange, CatalogDetails {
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
            "Build down by rank in the same suit. Move an exposed descending run in one suit.",
            "Only a King or a run headed by a King can fill an empty column.",
            "Play only the top of the waste. Cards sent to the foundations stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating facing", "no redeal"],
    navigation: Navigation::Piles,
});
