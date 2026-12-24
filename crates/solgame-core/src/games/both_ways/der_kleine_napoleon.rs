use super::builders::{
    dealt_homes, homes_go_one_way, with_locked_cells, BUILD, HOME, NO_STOCK, SIDE, VACANT,
};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("der-kleine-napoleon", "Der kleine Napoleon", None);

pub fn der_kleine_napoleon() -> Arc<GameSpec> {
    let mut spec = with_locked_cells(IDENTITY, &dealt_homes(), 1, false);
    homes_go_one_way(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, der_kleine_napoleon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "A single cell takes a card at any time, but only gives it back late.",
        layout: "Four cards of one rank start the foundations. Eight columns hold five open cards each, and two side piles hold four. The cell is empty.",
        stock: NO_STOCK,
        moves: &[
            HOME,
            BUILD,
            SIDE,
            VACANT,
            "The cell takes any one card. The card stays locked there until one of the two side piles is empty.",
        ],
        tip: "Look at the whole table before you choose which way the foundations go, because all four must go the same way. Then clear one side pile.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["both ways", "one cell", "locked cell", "all cards open"],
    navigation: Navigation::Piles,
});
