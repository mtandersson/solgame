use std::sync::Arc;

use super::table::{Table, Target};
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("panther-creek", "Panther Creek", None);

pub fn panther_creek() -> Arc<GameSpec> {
    Table {
        decks: 4,
        columns: 12,
        height: 12,
        target: Target::Waste,
        wraps: false,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, panther_creek, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Golf with four decks and twelve long columns.",
        layout: "Twelve columns hold twelve open cards each. One card starts the waste and the other 63 are the stock.",
        tip: "Keep the columns about equally long. Twelve top cards give more choice than six.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "no wrapping", "single pass"],
    navigation: Navigation::Piles,
});
