use super::top_pairs::{top_pairs, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("doublet-cell", "Doublet Cell", None);

pub fn doublet_cell() -> Arc<GameSpec> {
    let heights = [7, 7, 7, 7, 6, 6, 6, 6];
    let mut spec = Arc::unwrap_or_clone(top_pairs(IDENTITY, &heights, 7, Supply::None));
    let cells = ZoneSpec::row("cell", Cell, Layout::Pile, 4, (2, 0));
    spec.zones.extend(cells.map(|cell| cell.capacity(1)));
    let pair = spec.pair.as_mut().expect("equal ranks");
    pair.from.push(Cell);
    let never = Link::ANY.step(RankStep::Never);
    spec.rules
        .push(MoveRule::single(Tableau, Cell, never, EmptyAccepts::Any));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, doublet_cell, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Take away pairs with four cells to help.",
        layout: "The whole deck lies open in eight columns: four of seven cards and four of six. Four cells start empty.",
        objective: "Take away all cards in pairs of the same rank.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Take away two cards of the same rank from the ends of the columns and from the cells.",
            "The last card of a column can go to an empty cell. It never comes back to a column.",
            "There is no building, and an empty column stays empty.",
        ],
        tip: "A card in a cell can wait for its partner, but the cell is lost until it comes. Never fill all four.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["pairs", "equal ranks", "temporary cells", "open information"],
});
