use super::fours::same_rank;
use super::pile_on::pile;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("relaxed-pile-on", "Relaxed PileOn", None);

pub fn relaxed_pile_on() -> Arc<GameSpec> {
    let mut spec = pile(IDENTITY);
    spec.zones
        .push(ZoneSpec::new("cell1", Cell, Layout::Pile, (7, 2)).capacity(1));
    let any = Link::ANY.step(RankStep::Never);
    spec.rules
        .push(MoveRule::single(Tableau, Cell, any, EmptyAccepts::Any));
    spec.rules
        .push(same_rank(Cell, MaxRun::One, EmptyAccepts::Any));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, relaxed_pile_on, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 200 }),
    family: Family::Other,
    rules: RuleText {
        summary: "PileOn with a cell to help.",
        layout: "Thirteen piles of four open cards, two empty places and an empty cell.",
        objective: "Bring the four cards of each rank together in a pile of their own. Two places and the cell are empty in the end.",
        moves: &[
            "Put a card on another of the same rank, wherever it lies on top. Cards of one rank that lie together move together.",
            "A pile holds four cards at most.",
            "An empty place takes any card, or several of the same rank.",
            "The cell holds one card, whichever you like.",
        ],
        tip: "Use the cell for the stranger that lies on three cards of a rank, and the places for the ranks themselves.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same rank", "all cards open", "one cell", "sorting"],
});
