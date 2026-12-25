use super::builders::row_stock_yukon;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("griffon", "Griffon", None);

pub fn griffon() -> Arc<GameSpec> {
    row_stock_yukon(IDENTITY, 7, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    griffon,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
        family: Family::Yukon,
        rules: RuleText {
            summary: "Move exposed tails and add more cards a row at a time.",
            layout:
                "7 columns have one through 7 cards, with every card open. The stock has 76 cards.",
            tip: "Use vacancies to uncover more cards before dealing another row.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "Yukon", "stock rows"],
    },
);
