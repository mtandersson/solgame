use super::territory::territory;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("northwest-territory", "Northwest Territory", None);

pub fn northwest_territory() -> Arc<GameSpec> {
    territory(IDENTITY, 8, EmptyAccepts::Any)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, northwest_territory, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Klondike columns with every card open, and a bouquet for a stock.",
        layout: "Eight columns hold one to eight open cards. The other sixteen cards lie one by one in the reserve.",
        tip: "The first columns are quickly empty. Any card may fill them, so keep one free as long as you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["bouquet", "open tableau", "runs", "no stock"],
});
