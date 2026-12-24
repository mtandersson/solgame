use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion-ii", "Scorpion II", None);

pub fn scorpion_ii() -> Arc<GameSpec> {
    let columns = [vec![(7, 4); 3], vec![(7, 7); 4]].concat();
    Table {
        rows: Some(ROWS),
        ..Table::scorpion(1, columns)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scorpion_ii, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with nine hidden cards instead of twelve.",
        layout: "Seven columns of seven cards. The first three hide their bottom three cards; the rest are open. Three cards are left as the stock.",
        tip: "Look for loops before you move: a card that waits for one lying below itself has to be freed first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit"],
    navigation: Navigation::Piles,
});
