use super::table::{Finish, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion-towers", "Scorpion Towers", None);

pub fn scorpion_towers() -> Arc<GameSpec> {
    Table {
        onto: SAME_SUIT,
        empty: EmptyAccepts::RankFirst(Rank::King),
        finish: Finish::Columns(SAME_SUIT),
        cells: 4,
        ..Table::spider(1, vec![(5, 5); 10])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scorpion_towers, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Seahaven Towers without foundations: sort the suits in the columns.",
        layout: "Ten columns of five open cards. The last two cards are dealt to two of the four cells.",
        tip: "Bring all four Kings to the bottom of a column. After that every gap is a free place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["open tableau", "four cells", "same suit", "sorted columns"],
    navigation: Navigation::Piles,
});
