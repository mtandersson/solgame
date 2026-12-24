use std::sync::Arc;

use super::royal_family::family;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("indefatigable", "Indefatigable", None);

pub fn indefatigable() -> Arc<GameSpec> {
    family(IDENTITY, Rank::Ace, RankStep::Ascending, 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, indefatigable, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Royal Family built up from the Aces, with two redeals.",
        layout: "The four Aces start the foundations. The other 48 cards form twelve open columns of four.",
        stock: "Twice, at any time, you may redeal (D). The columns are gathered from left to right, each from its bottom card, and dealt out again without a shuffle, one card to each of the twelve columns in turn.",
        tip: "Nearly every deal can be won. Try to do it without a redeal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open tableau", "in suit", "two redeals"],
    navigation: Navigation::Piles,
});
