use super::territory::territory;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("klondike-territory", "Klondike Territory", None);

pub fn klondike_territory() -> Arc<GameSpec> {
    territory(IDENTITY, 7, EmptyAccepts::Any)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, klondike_territory, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Northwest Territory with one column less and a larger reserve.",
        layout: "Seven columns hold one to seven open cards. The other 24 cards lie one by one in the reserve.",
        tip: "All 24 reserve cards can be played at any time, so look there first for the card that a column needs.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["bouquet", "open tableau", "runs", "no stock"],
});
