use std::sync::Arc;

use super::redealt::{in_order, Redealt};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("unusual", "Unusual", None);

pub fn unusual() -> Arc<GameSpec> {
    Redealt::new(2, 24, 2, in_order(4, true)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, unusual, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Cruel with two decks.",
        layout: "The eight Aces start the foundations. The other cards form 24 open columns of four.",
        stock: "Redeal (D) whenever it would change the columns: they are picked up from left to right, each from its top card, and laid out again four at a time. There is no shuffle and no limit on redeals.",
        tip: "With two copies of every card, look for the one that is easier to reach before you redeal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "fans", "ordered redeal"],
    navigation: Navigation::Piles,
});
