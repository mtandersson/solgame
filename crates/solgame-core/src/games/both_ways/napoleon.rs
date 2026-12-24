use super::builders::{
    dealt_homes, homes_go_one_way, with_locked_cells, BUILD, HOME, NO_STOCK, SIDE, VACANT,
};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("napoleon", "Napoleon", None);

pub fn napoleon() -> Arc<GameSpec> {
    let mut spec = with_locked_cells(IDENTITY, &dealt_homes(), 2, true);
    homes_go_one_way(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, napoleon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Der kleine Napoleon with two cells, each locked by a side pile of its own.",
        layout: "Four cards of one rank start the foundations. Eight columns hold five open cards each, and two side piles hold four. The two cells are empty.",
        stock: NO_STOCK,
        moves: &[
            HOME,
            BUILD,
            SIDE,
            VACANT,
            "Each cell takes any one card. The card stays locked there until a side pile is empty: the left one for the left cell, the right one for the right cell.",
        ],
        tip: "Put a card in the cell whose side pile you can clear first. The other cell keeps its card until its own pile is gone.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["both ways", "two cells", "locked cells", "all cards open"],
    navigation: Navigation::Piles,
});
