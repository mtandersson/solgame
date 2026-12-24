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
    BuiltinIdentity::new("inverted-spider-2suit", "Inverted Spider (two suits)", None);

pub fn inverted_two_suits() -> Arc<GameSpec> {
    finish_variant(inverted(spider(true), IDENTITY))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, inverted_two_suits, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::CountedRuns(10)), focus: FocusPolicy::ColumnsAndStock, ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider turned around, with two suits: build runs up from the Ace to the King.",
        layout: "Ten columns hold 54 cards, with six in each of the first four and five in each of the rest. Only the top cards show. Hearts and spades each appear in four copies per rank.",
        tip: "Prefer moves that keep a suit together: only a run of one suit moves as a whole.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["runs up", "two suits", "stock rows"],
    navigation: Navigation::Piles,
});
