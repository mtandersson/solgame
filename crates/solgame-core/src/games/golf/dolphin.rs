use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dolphin", "Dolphin", None);

pub fn dolphin() -> Arc<GameSpec> {
    with_cells(IDENTITY, 1, 4, vec![7, 7, 7, 7, 6, 6, 6, 6])
}

/// Open columns and cells that play to one foundation, up and round.
pub(super) fn with_cells(
    identity: BuiltinIdentity,
    decks: u8,
    cells: u8,
    heights: Vec<u8>,
) -> Arc<GameSpec> {
    let mut spec = GameSpec::named(identity);
    spec.decks = decks;
    spec.zones = ZoneSpec::row("cell", Cell, Layout::Pile, cells, (0, 0))
        .map(|cell| cell.capacity(1))
        .collect();
    let home = ZoneSpec::new("foundation1", Foundation, Layout::Pile, (cells + 2, 0));
    spec.zones.push(home.capacity(52 * decks));
    spec.zones.extend(ZoneSpec::columns(heights.len() as u8));
    spec.deal = vec![DealStep::open(Tableau, heights)];
    let rule = |from, to, rank| MoveRule::single(from, to, Link::ANY.step(rank), EmptyAccepts::Any);
    spec.rules = vec![
        rule(Tableau, Foundation, RankStep::AscendingWrap),
        rule(Cell, Foundation, RankStep::AscendingWrap),
        rule(Tableau, Cell, RankStep::Never),
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dolphin, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 400 }),
    family: Family::Golf,
    rules: RuleText {
        summary: "One foundation up through all 52 cards, with four cells to help.",
        layout: "Eight columns hold 52 open cards: the first four have seven and the others six. Four cells and the only foundation start empty.",
        objective: "Bring all cards onto one foundation, up by one rank at a time, whatever the suits. Any card can start it, and an Ace goes on a King.",
        tip: "Start with a rank whose next cards lie near the ends. A cell is best spent on a card that comes soon.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one foundation", "four cells", "open cards"],
});
