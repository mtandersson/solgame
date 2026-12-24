use super::auld_lang_syne::rows;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tam-o-shanter", "Tam O’Shanter", None);

pub fn tam_o_shanter() -> Arc<GameSpec> {
    rows(IDENTITY, 4, false).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tam_o_shanter, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Auld Lang Syne with the Aces left in the deck.",
        layout: "Each of four columns starts with one open card. The other 48 cards are the stock, and four foundations start empty.",
        tip: "Nothing goes home before the first Ace turns up, so much depends on luck. Leave no choice unused before the next row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four columns", "rows", "Aces in the deck"],
    navigation: Navigation::Piles,
});
