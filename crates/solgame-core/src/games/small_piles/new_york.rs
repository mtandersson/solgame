use super::builders::{one_at_a_time, with_side_piles};
use crate::games::klondike::table::{dealt_base, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("new-york", "New York", None);

pub fn new_york() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ALTERNATING
    };
    let table = Table {
        onto: down,
        run: down,
        max_run: MaxRun::One,
        ..one_at_a_time(1)
    };
    let mut spec = with_side_piles(table, IDENTITY, 104);
    dealt_base(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, new_york, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Every card you turn up needs a home, or a place on one of three side piles.",
        layout: "One card starts its foundation and sets the starting rank for all eight. Eight columns hold one open card each. Three side piles beside them are empty. The other 95 cards are the stock.",
        stock: "Turn up one card. It has to be played or put on a side pile before the next one can be turned up. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. A King goes on an Ace.",
            "An empty column takes a card from the waste or from a side pile, not from another column.",
            "Any card from the waste can go on a side pile. Only the top card of a side pile can be played, and it never goes to another one.",
        ],
        tip: "Give each side pile a range of ranks and keep the high ones of that range at the bottom.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "three side piles", "dealt base rank", "one pass"],
    navigation: Navigation::Piles,
});
