use super::table::{Finish, Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("daddy-longlegs", "Daddy Longlegs", None);

pub fn daddy_longlegs() -> Arc<GameSpec> {
    Table {
        onto: Link::UP_IN_SUIT,
        empty: EmptyAccepts::Rank(Rank::Ace),
        finish: Finish::Columns(Link::UP_IN_SUIT),
        rows: Some(ROWS),
        ..Table::scorpion(1, vec![(1, 1); 4])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, daddy_longlegs, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Build upwards from the Aces on four long columns.",
        layout: "Four columns of one open card. The other 48 cards are the stock.",
        tip: "The end of a column is where it can grow. Bring the next card there together with all that lies on it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["unordered groups", "builds up", "stock rows", "sorted columns"],
    navigation: Navigation::Piles,
});
