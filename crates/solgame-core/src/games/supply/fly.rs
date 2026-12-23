use std::sync::Arc;

use super::waste_heaps::{heaps, with_reserve, UP};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fly", "Fly", None);

pub fn fly() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve};
    with_reserve(
        heaps(IDENTITY, 2, 5, UP),
        vec![
            DealStep::RanksToPiles {
                role: Foundation,
                ranks: vec![Rank::Ace; 8],
            },
            DealStep::BatchEach {
                role: Reserve,
                count: 13,
                face_up: true,
            },
        ],
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fly, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Frog with all eight Aces on the foundations from the start.",
        layout: "The eight Aces start the foundations. Thirteen open cards form the reserve, one open card lies beside the stock of 82, and five heaps start empty.",
        tip: "Twos go home at once. Use the heaps for runs that go down, so that they come off in order.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "five heaps", "reserve"],
    navigation: Navigation::Piles,
});
