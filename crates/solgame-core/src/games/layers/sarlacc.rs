use super::builders::{layers, COVERED, DESKTOP, DROP};
use crate::games::klondike::table::{equal, with_cells, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sarlacc", "Sarlacc", None);

pub fn sarlacc() -> Arc<GameSpec> {
    let table = Table {
        opening: equal(52, 1, 1),
        max_run: MaxRun::FreeCellsOnly,
        ..Table::new(1, 52, Feed::Nothing)
    };
    let mut spec = layers(IDENTITY, &[10, 11, 10, 11, 10], table);
    let from_cells: Vec<_> = spec
        .rules
        .iter()
        .map(|rule| MoveRule {
            from: ZoneRole::Cell,
            max_run: MaxRun::One,
            ..*rule
        })
        .collect();
    spec.rules.extend(from_cells);
    with_cells(&mut spec, 6, 1);
    for (cell, column) in spec.zones_of(ZoneRole::Cell).into_iter().zip(0..) {
        spec.zones[cell.index()].grid = (column, 0);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sarlacc, CatalogDetails {
    desktop: DESKTOP,
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with six cells and a wall of 52 cards that cover each other.",
        layout: "All cards lie open in five rows of ten and eleven. Each row covers the one before it. The six cells are empty.",
        stock: "All cards are dealt. There is no stock and no redeal.",
        moves: &[
            "Build the foundations up in suit from Ace to King.",
            "Every card of the wall starts a column. Build down in alternating colours. You can move as many cards together as the empty cells allow, plus one.",
            "Each cell holds any one card.",
            COVERED,
            DROP,
            "A King or a run from a King can go to an empty place in the back row. The other places stay empty.",
        ],
        tip: "The cells fill up fast, so take only cards that open something. A drop needs no cell at all, however long the column is.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["freecell style", "overlapping", "drop down", "six cells"],
    navigation: Navigation::Piles,
});
