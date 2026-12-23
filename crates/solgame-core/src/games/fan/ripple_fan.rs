use std::sync::Arc;

use super::redealt::{in_order, Redealt};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ripple-fan", "Ripple Fan", None);

pub fn ripple_fan() -> Arc<GameSpec> {
    Redealt {
        aces_home: false,
        ..Redealt::new(1, 13, 2, in_order(4, true))
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ripple_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Cruel with thirteen columns, and Aces that you must find yourself.",
        layout: "All 52 cards form thirteen open columns of four.",
        stock: "Redeal (D) whenever it would change the columns: they are picked up from left to right, each from its top card, and laid out again four at a time. There is no shuffle and no limit on redeals.",
        tip: "A redeal regroups the cards by fours. Play a card early or late in the row to move the cuts where you want them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "open tableau", "ordered redeal"],
    navigation: Navigation::Piles,
});
