use std::sync::Arc;

use super::table::{Table, Target};
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lincoln-greens", "Lincoln Greens", None);

pub fn lincoln_greens() -> Arc<GameSpec> {
    Table {
        decks: 4,
        columns: 12,
        height: 12,
        target: Target::Waste,
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lincoln_greens, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Panther Creek where King and Ace are neighbours.",
        layout: "Twelve columns hold twelve open cards each. One card starts the waste and the other 63 are the stock.",
        tip: "Chains can go round and round. Follow the one that opens the longest column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["four decks", "wrapping", "single pass"],
    navigation: Navigation::Piles,
});
