use std::sync::Arc;

use super::redealt::{in_order, Redealt};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("perseverance", "Perseverance", None);

pub fn perseverance() -> Arc<GameSpec> {
    Redealt {
        max_run: MaxRun::Unlimited,
        ..Redealt::new(1, 12, 2, in_order(4, false))
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, perseverance, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Cruel with runs that move, and a redeal that changes less.",
        layout: "The Aces start the foundations. The other cards form twelve open columns of four.",
        stock: "Redeal (D) whenever it would change the columns: they are picked up from left to right, each from its bottom card, and laid out again four at a time. There is no shuffle and no limit on redeals.",
        tip: "The redeal keeps most neighbours together. Lengthen a column to push all cards after it along.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "suited runs", "ordered redeal"],
    navigation: Navigation::Piles,
});
