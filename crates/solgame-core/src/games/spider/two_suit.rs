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
        stock: "Deal a row of ten only when every column has a card. There are five rows and no redeal.",
        tip: "Try to put a card on its own suit if both placements reveal the same number of cards.",
        objective: "Clear all eight complete king-to-ace runs.",
        moves: &[
            "Build downward by one rank regardless of suit. Ordinary group moves must be face up and in one suit.",
            "A face-up mixed run can use the shortcut if each extra suited group has a spare empty column and no hidden card would be exposed.",
            "Any movable card or run may fill a gap. Reveal a card when it is uncovered.",
            "A single-suit King-to-Ace run clears automatically.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["runs", "two suits", "stock rows"],
    navigation: Navigation::Piles,
});
