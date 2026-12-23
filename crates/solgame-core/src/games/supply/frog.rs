use std::sync::Arc;

use super::waste_heaps::{heaps, with_reserve, UP};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("frog", "Frog", None);

pub fn frog() -> Arc<GameSpec> {
    with_reserve(
        heaps(IDENTITY, 2, 5, UP),
        vec![DealStep::PileWithRankHome {
            role: ZoneRole::Reserve,
            count: 13,
            rank: Rank::Ace,
            home: ZoneRole::Foundation,
        }],
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, frog, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sir Tommy with two decks, five heaps and a reserve that must be played home.",
        layout: "Thirteen open cards form the reserve. Aces that turn up while it is dealt go straight to the foundations and are replaced; if none does, the next Ace of the stock starts the first foundation. One open card lies beside the stock, and five heaps start empty.",
        tip: "The reserve can only go home, so read it from the top and get ready for its cards in that order.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "five heaps", "reserve"],
    navigation: Navigation::Piles,
}).also_called(&["Toad", "Toad in the Hole"]);
