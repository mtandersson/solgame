use std::sync::Arc;

use super::builders::arithmetic;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("calculation", "Calculation", None);
pub const CALCULATION: &str = IDENTITY.key;

pub fn calculation() -> Arc<GameSpec> {
    arithmetic(IDENTITY, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, calculation, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Build four arithmetic progressions while managing four holding piles.",
        layout: "The four foundations start at A, 2, 3 and 4. Four holding piles begin empty and one stock card starts face up.",
        stock: "Use the open waste card before turning over another. There is no redeal.",
        tip: "Watch the next rank in each progression before placing the open card in a holding pile.",
        objective: "Build the four foundations to thirteen cards each, ending at King.",
        moves: &[
            "From left to right, the foundations add 1, 2, 3 or 4 to the top rank. Subtract 13 if the sum passes King. Suits do not matter.",
            "The open waste card can go to a foundation or any holding pile. Only a holding pile's top card can move and it must go to a foundation.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["arithmetic", "holding piles", "one deck"],
    navigation: Navigation::Piles,
}).also_called(&["Broken Intervals", "Hopscotch", "Four Kings"]);
