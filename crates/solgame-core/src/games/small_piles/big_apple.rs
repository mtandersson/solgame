use super::builders::{one_at_a_time, with_side_piles};
use crate::games::klondike::table::{dealt_base, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-apple", "Big Apple", None);

pub fn big_apple() -> Arc<GameSpec> {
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
    let mut spec = with_side_piles(table, IDENTITY, 1);
    dealt_base(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_apple, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Gotham with three cells in place of the side piles.",
        layout: "One card starts its foundation and sets the starting rank for all eight. Eight columns hold three open cards each. Three cells beside them are empty. The other 79 cards are the stock.",
        stock: "Turn up one card. It has to be played or put in a cell before the next one can be turned up. There is no redeal.",
        moves: &[
            "Build the columns down whatever the suit. A King goes on an Ace. Cards in sequence move together, however many.",
            "An empty column takes a card from the waste or from a cell, not from another column.",
            "Each cell holds one card, from the waste or from a column.",
        ],
        tip: "When the cells are full and the open card fits nowhere, the game is over. Always keep one cell free.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "three cells", "any suit", "dealt base rank"],
    navigation: Navigation::Piles,
});
