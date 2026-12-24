use std::sync::Arc;

use super::builders::finish_variant;
use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    FocusPolicy, Navigation, RuleText, Strip,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::GameSpec;
use crate::games::inverted::inverted;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "inverted-spider-4suit",
    "Inverted Spider (four suits)",
    None,
);

pub fn inverted_four_suits() -> Arc<GameSpec> {
    finish_variant(inverted(
        spider_with_profile(SpiderProfile::FourSuit),
        IDENTITY,
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, inverted_four_suits, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::CountedRuns(10)), focus: FocusPolicy::ColumnsAndStock, ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider turned around, with four suits: build runs up from the Ace to the King.",
        layout: "Ten columns hold 54 cards, with six in each of the first four and five in each of the rest. Only the top cards show. All four suits are in play.",
        tip: "Turn hidden cards first, and use an empty column to sort a run into one suit.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["runs up", "four suits", "stock rows"],
    navigation: Navigation::Piles,
});
