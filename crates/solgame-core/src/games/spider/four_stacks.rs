use super::table::{Finish, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("four-stacks", "Four Stacks", None);

pub fn four_stacks() -> Arc<GameSpec> {
    let columns = [vec![(13, 13); 4], vec![(0, 0); 6]].concat();
    Table {
        onto: ALTERNATING,
        run: ALTERNATING,
        finish: Finish::Columns(ALTERNATING),
        ..Table::spider(1, columns)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    four_stacks,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Spider,
        rules: RuleText {
            summary: "Four tall stacks and six empty columns to sort them in.",
            layout: "Four columns of thirteen open cards, and six empty ones.",
            tip: "The six gaps go fast. Dig where the cards you lift off fit on each other.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &[
            "open tableau",
            "empty columns",
            "alternating colours",
            "sorted columns",
        ],
        navigation: Navigation::Piles,
    },
);
