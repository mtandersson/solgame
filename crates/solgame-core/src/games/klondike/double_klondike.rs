use super::variant_builders::two_deck_staircase;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-klondike", "Double Klondike", None);
pub const DOUBLE_KLONDIKE: &str = IDENTITY.key;

pub fn double_klondike() -> Arc<GameSpec> {
    two_deck_staircase(IDENTITY, 9, EmptyAccepts::Rank(Rank::King))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_klondike, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::NineCompact),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Play with two decks, building eight foundations in suit.",
        layout: "Nine columns hold one through nine cards with only their tips open. The remaining 59 cards form the stock.",
        tip: "Keep both foundation piles of a suit within reach so either copy of its next card has a home.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colors", "draw one", "one redeal"],
    navigation: Navigation::Piles,
})
.also_called(&["Gargantua"]);
