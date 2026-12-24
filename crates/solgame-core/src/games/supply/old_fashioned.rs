use super::auld_lang_syne::rows;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("old-fashioned", "Old Fashioned", None);

pub fn old_fashioned() -> Arc<GameSpec> {
    rows(IDENTITY, 6, true).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, old_fashioned, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Auld Lang Syne with six columns.",
        layout: "Four Aces start the foundations. Each of six columns starts with one open card, and the other 42 cards are the stock.",
        tip: "Six cards at a time bury less than four. Still, play every card home that lets another one follow before you deal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["six columns", "rows", "any suit"],
    navigation: Navigation::Piles,
});
