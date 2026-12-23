use super::spider;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    FocusPolicy, Navigation, RuleText, Strip,
};

pub(super) const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "spider-2suit",
    "Spider (two suits)",
    Some("Spider · Two Suits"),
);
pub const SPIDER_2SUIT: &str = IDENTITY.key;

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || spider(true), CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CountedRuns(10)),
        focus: FocusPolicy::ColumnsAndStock,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Build runs of hearts or spades from king to ace.",
        layout: "Ten columns hold 54 cards, with six in each of the first four and five in each of the rest. Only the top cards are visible. Hearts and spades each appear in four copies per rank.",
        tip: "Try to put a card on its own suit if both placements reveal the same number of cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["runs", "two suits", "stock rows"],
    navigation: Navigation::Piles,
});
