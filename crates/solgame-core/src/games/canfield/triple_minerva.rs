use super::builders::athena_with_reserve;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-minerva", "Triple Minerva", None);

pub fn triple_minerva() -> Arc<GameSpec> {
    athena_with_reserve(IDENTITY, 3, 12, 15, Redeals::Limited(1))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_minerva, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Minerva with three decks and twelve columns.",
        layout: "Twelve columns hold four cards each: hidden, open, hidden, open. Fifteen open cards form the reserve and the other 93 are the stock.",
        tip: "The reserve is long. Give its next card a place before you turn the stock again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "open reserve", "one redeal"],
    navigation: Navigation::Piles,
});
