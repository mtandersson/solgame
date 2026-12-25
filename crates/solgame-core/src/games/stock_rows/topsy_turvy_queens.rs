use super::builders::lock_reserves;
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("topsy-turvy-queens", "Topsy-Turvy Queens", None);

pub fn topsy_turvy_queens() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(8, 4, 4),
        onto: SAME_SUIT.step(RankStep::DescendingWrap),
        run: SAME_SUIT.step(RankStep::DescendingWrap),
        empty: EmptyAccepts::Any,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, topsy_turvy_queens, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Foundations from King over Ace to Queen, and seven locked cards.",
        layout: "Eight open columns of four cards. Seven hidden cards lie above the first seven foundations. The other 65 cards are the stock.",
        moves: &[
            "Build the columns down in suit, and go on from Ace to King. Cards in sequence move together. Any card or run can fill an empty column.",
            "Each locked card belongs to the foundation under it. Once that one is full, the card turns up and can be played.",
            "Cards stay on the foundations.",
        ],
        tip: "A King fits on an Ace in the columns too. Such a run goes home in one stretch once its King is free.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "locked cards", "suited sequences", "two redeals"],
});
