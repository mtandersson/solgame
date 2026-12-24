use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("ukrainian-solitaire", "Ukrainian Solitaire", None);

pub fn ukrainian_solitaire() -> Arc<GameSpec> {
    let columns = [(1, 1), (6, 5), (7, 5), (8, 5), (9, 5), (10, 5), (11, 5)].into();
    Table::scorpion(1, columns).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ukrainian_solitaire, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Russian Solitaire where only whole suits leave the table.",
        layout: "Seven columns. The first is one open card. The others have five open cards on top of one to six hidden ones.",
        tip: "No single card ever goes home, so every Ace has to wait on its Two. Turn up hidden cards first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["unordered groups", "same suit", "whole runs"],
    navigation: Navigation::Piles,
}).also_called(&["Russian Spider"]);
