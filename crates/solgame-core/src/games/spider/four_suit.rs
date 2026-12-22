use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    FocusPolicy, Navigation, RuleText, Strip,
};
use crate::engine::spider::SpiderProfile;

pub(super) const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "spider-4suit",
    "Spider (four suits)",
    Some("Spider · Four Suits"),
);
pub const SPIDER_4SUIT: &str = IDENTITY.key;

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || spider_with_profile(SpiderProfile::FourSuit), CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CountedRuns(10)),
        focus: FocusPolicy::ColumnsAndStock,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Build with all four suits and clear eight complete runs.",
        layout: "Two decks are split into ten columns and a stock. The first four columns hold six cards each; the rest hold five. Only the top cards show.",
        stock: "Five stock rows add one card to each column. Every column must be occupied before dealing; there is no redeal.",
        tip: "Do not bury a long suited run under an off-suit card unless it buys you something useful.",
        objective: "Clear all eight complete king-to-ace runs.",
        moves: &[
            "Build downward by one rank regardless of suit. Ordinary group moves must be face up and in one suit.",
            "A face-up mixed run can use the shortcut if each extra suited group has a spare empty column and no hidden card would be exposed.",
            "Any movable card or run can fill a gap; uncovered cards turn face up.",
            "Complete suited King-to-Ace runs clear automatically.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["runs", "four suits", "stock rows"],
    navigation: Navigation::Piles,
});
