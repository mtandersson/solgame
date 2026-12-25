use crate::games::freecell::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("vineyard", "Vineyard", None);

pub fn vineyard() -> Arc<GameSpec> {
    Table::new(1, 10, 0).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    vineyard,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
        family: Family::BakersDozen,
        rules: RuleText {
            summary: "Ten open columns in alternating colours and no cells.",
            layout: "The first two columns hold six open cards each and the other eight hold five.",
            tip: "The first empty column decides the game. Pick a column that holds low cards.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["ten columns", "alternating colours", "open information"],
    },
);
