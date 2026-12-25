use super::builders::lock_reserves;
use crate::games::klondike::table::{equal, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("locked-cards", "Locked Cards", None);

pub fn locked_cards() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(8, 5, 5),
        onto: ALTERNATING,
        run: ALTERNATING,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(2),
            },
        )
    }
    .spec(IDENTITY);
    lock_reserves(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, locked_cards, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Seven cards stay locked until their foundations are full.",
        layout: "Eight open columns of five cards. Seven hidden cards lie above the first seven foundations. The other 57 cards are the stock.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Any card or run can fill an empty column.",
            "Each locked card belongs to the foundation under it. Once that one is full, the card turns up and can be played.",
            "Cards stay on the foundations.",
        ],
        tip: "Fill one foundation at a time. The first full one frees a card that others may be waiting for.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "locked cards", "draw one", "two redeals"],
});
