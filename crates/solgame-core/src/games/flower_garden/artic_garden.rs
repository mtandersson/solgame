use super::territory::territory;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("artic-garden", "Artic Garden", None);

pub fn artic_garden() -> Arc<GameSpec> {
    territory(IDENTITY, 8, EmptyAccepts::Rank(Rank::King))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, artic_garden, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Northwest Territory where only Kings start a column.",
        layout: "Eight columns hold one to eight open cards. The other 16 cards lie open beside them.",
        tip: "The first columns are short, but an empty one helps only when a King is ready.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "sixteen reserve cards", "kings to empty columns", "no stock"],
});
