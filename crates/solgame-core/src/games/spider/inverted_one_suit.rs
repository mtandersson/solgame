use std::sync::Arc;

use super::builders::finish_variant;
use super::spider;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    FocusPolicy, Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;
use crate::games::inverted::inverted;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("inverted-spider-1suit", "Inverted Spider (one suit)", None);

pub fn inverted_one_suit() -> Arc<GameSpec> {
    finish_variant(inverted(spider(false), IDENTITY))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, inverted_one_suit, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::CountedRuns(10)), focus: FocusPolicy::ColumnsAndStock, ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider turned around, with one suit: build runs up from the Ace to the King.",
        layout: "Ten columns hold 54 cards, with six in each of the first four and five in each of the rest. Only the top cards show. Both decks use one suit.",
        tip: "An Ace can only start a column, so an empty column is the place for one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs up", "one suit", "stock rows"],
    navigation: Navigation::Piles,
});
