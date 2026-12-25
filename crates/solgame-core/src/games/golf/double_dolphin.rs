use super::dolphin::with_cells;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-dolphin", "Double Dolphin", None);

pub fn double_dolphin() -> Arc<GameSpec> {
    let heights = [[11; 4].as_slice(), &[10; 6]].concat();
    with_cells(IDENTITY, 2, 5, heights)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_dolphin, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 420 }),
    family: Family::Golf,
    rules: RuleText {
        summary: "One foundation up through 104 cards, with five cells to help.",
        layout: "Ten columns hold 104 open cards: the first four have eleven and the others ten. Five cells and the only foundation start empty.",
        objective: "Bring all cards onto one foundation, up by one rank at a time, whatever the suits. Any card can start it, and an Ace goes on a King.",
        tip: "Each rank comes eight times. When you have a choice, take the card that lies on what you need next.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "one foundation", "five cells", "open cards"],
});
