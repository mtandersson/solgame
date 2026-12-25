use super::builders::lock_reserves;
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kings-secrets", "King’s Secrets", None);

pub fn kings_secrets() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(8, 5, 5),
        onto: SAME_SUIT.step(RankStep::DescendingWrap),
        run: SAME_SUIT.step(RankStep::DescendingWrap),
        empty: EmptyAccepts::Rank(Rank::Queen),
        base: Rank::King,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kings_secrets, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Topsy-Turvy Queens with longer columns that only Queens can refill.",
        layout: "Eight open columns of five cards. Seven hidden cards lie above the first seven foundations. The other 57 cards are the stock.",
        moves: &[
            "Build the columns down in suit, and go on from Ace to King. Cards in sequence move together. Only a Queen, or a run headed by a Queen, can fill an empty column.",
            "Each locked card belongs to the foundation under it. Once that one is full, the card turns up and can be played.",
            "Cards stay on the foundations.",
        ],
        tip: "The Queen is the last card of each foundation, so a Queen in an empty column is never in the way.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "locked cards", "suited sequences", "two redeals"],
});
