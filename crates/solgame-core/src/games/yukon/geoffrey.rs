use crate::games::prelude::*;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("geoffrey", "Geoffrey", None);

pub fn geoffrey() -> Arc<GameSpec> {
    let columns = [[(7, 7); 4], [(6, 2); 4]].concat();
    Table::russian(1, columns).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, geoffrey, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Four open columns beside four that hide most of their cards.",
        layout: "The first four columns have seven open cards each. The other four have six cards, of which only the last two are open.",
        tip: "All sixteen hidden cards lie on the right. Spend your moves there first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["yukon family", "eight columns", "same suit"],
    navigation: Navigation::Piles,
});
