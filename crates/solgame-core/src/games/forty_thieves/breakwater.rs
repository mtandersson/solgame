use std::sync::Arc;

use super::builders::interchange_family;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("breakwater", "Breakwater", None);
pub const BREAKWATER: &str = IDENTITY.key;

pub fn breakwater() -> Arc<GameSpec> {
    interchange_family(
        IDENTITY,
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        EmptyAccepts::Any,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, breakwater, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build eight foundations from two decks and seven partly hidden columns.",
        layout: "Seven columns receive seven cards each. Cards two, four and six are face down. The other 55 cards form the stock.",
        tip: "Free a hidden card by clearing the visible cards above it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating facing", "no redeal"],
    navigation: Navigation::Piles,
});
