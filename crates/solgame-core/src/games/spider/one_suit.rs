use super::spider;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    FocusPolicy, Navigation, RuleText, Strip,
};

pub(super) const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "spider-1suit",
    "Spider (one suit)",
    Some("Spider · One Suit"),
);
pub const SPIDER_1SUIT: &str = IDENTITY.key;

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || spider(false), CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CountedRuns(10)),
        focus: FocusPolicy::ColumnsAndStock,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Build same-suit runs from king to ace to clear them.",
        layout: "Ten columns hold 54 cards: six in each of the first four, then five in each remaining column. Only the top cards show. Both decks use one suit.",
        tip: "Reveal buried cards and keep a spare column for untangling long runs.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "one suit", "stock rows"],
    navigation: Navigation::Piles,
});
