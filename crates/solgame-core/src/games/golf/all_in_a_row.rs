use std::sync::Arc;

use super::table::{Table, Target};
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("all-in-a-row", "All in a Row", None);

pub fn all_in_a_row() -> Arc<GameSpec> {
    Table {
        decks: 1,
        columns: 13,
        height: 4,
        target: Target::Piles(1),
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, all_in_a_row, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Golf with the whole deck on the table and no stock.",
        layout: "Thirteen columns hold four open cards each. The single foundation starts empty.",
        tip: "Any top card may start. Look for a rank that lets the chain run in both directions.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["wrapping", "no stock", "open information"],
    navigation: Navigation::Piles,
});
