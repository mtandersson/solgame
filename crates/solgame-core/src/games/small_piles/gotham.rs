use super::builders::{one_at_a_time, with_side_piles};
use crate::games::klondike::table::{dealt_base, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gotham", "Gotham", None);

pub fn gotham() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ANY_SUIT
    };
    let table = Table {
        onto: down,
        run: down,
        max_run: MaxRun::Unlimited,
        ..one_at_a_time(3)
    };
    let mut spec = with_side_piles(table, IDENTITY, 104);
    dealt_base(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gotham, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "New York with taller columns that build whatever the suit.",
        layout: "One card starts its foundation and sets the starting rank for all eight. Eight columns hold three open cards each. Three side piles beside them are empty. The other 79 cards are the stock.",
        stock: "Turn up one card. It has to be played or put on a side pile before the next one can be turned up. There is no redeal.",
        moves: &[
            "Build the columns down whatever the suit. A King goes on an Ace. Cards in sequence move together, however many.",
            "An empty column takes a card from the waste or from a side pile, not from another column.",
            "Any card from the waste can go on a side pile. Only the top card of a side pile can be played, and it never goes to another one.",
        ],
        tip: "Runs move freely between columns, but never into a gap. Save the gaps for cards from the side piles.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "three side piles", "any suit", "dealt base rank"],
    navigation: Navigation::Piles,
});
