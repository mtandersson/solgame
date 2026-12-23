use std::sync::Arc;

use super::builders::arithmetic;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("betsy-ross", "Betsy Ross", None);
pub const BETSY_ROSS: &str = IDENTITY.key;

pub fn betsy_ross() -> Arc<GameSpec> {
    arithmetic(IDENTITY, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, betsy_ross, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Use the waste to complete four progressions with no holding piles.",
        layout: "The immovable A, 2, 3 and 4 mark each foundation's step. The four playable foundations begin at 2, 4, 6 and 8.",
        stock: "Turn one card at a time onto the waste. Recycle the remaining waste at most twice.",
        tip: "Check all four needs before turning the next card over.",
        objective: "Reach King in all four playable foundations, with twelve cards in each. Leave the indicators in place.",
        moves: &[
            "Only the waste's top card can move. Build the foundations by 1, 2, 3 and 4 from left to right, wrapping past King.",
            "Ignore suit. The indicator cards are not playable cards.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["arithmetic", "two redeals", "one deck"],
    navigation: Navigation::Piles,
}).also_called(&["Musical", "Fairest", "Four Kings", "Plus Belle", "Quadruple Alliance"]);
