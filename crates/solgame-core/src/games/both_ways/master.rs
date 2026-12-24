use super::builders::{aces_home, with_locked_cells, BUILD, HOME, NO_STOCK, SIDE, VACANT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("master", "Master", None);

pub fn master() -> Arc<GameSpec> {
    with_locked_cells(IDENTITY, &aces_home(), 2, false).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, master, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Der kleine Napoleon with two cells and foundations that go up from the Aces.",
        layout: "The Aces start the foundations. Eight columns hold five open cards each, and two side piles hold four. The two cells are empty.",
        stock: NO_STOCK,
        moves: &[
            HOME,
            BUILD,
            SIDE,
            VACANT,
            "Each cell takes any one card. Cards in the cells stay locked until one of the two side piles is empty.",
        ],
        tip: "Turn long runs around by moving them card by card to another column of the same suit, so that the low cards come out first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["both ways", "two cells", "locked cells", "all cards open"],
    navigation: Navigation::Piles,
});
