use super::builders::link;
use super::two_way::{columns, filled_from, finished, onto_columns, table, up_and_down, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("caprice", "Caprice", None);

pub fn caprice() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::Rows, up_and_down());
    columns(&mut spec, 12, 12, 1, 1);
    spec.refill = filled_from(ZoneRole::Stock, None);
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::Any,
    ));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, caprice, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Rows of twelve fall on columns that build both ways in suit.",
        layout: "One Ace and one King of each suit start the foundations. Twelve open cards start the columns, and the other 84 are the stock.",
        tip: "Every empty column takes a card from the stock at once. Clear columns that way to see more cards before the next row covers them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "same suit", "stock rows"],
    navigation: Navigation::Piles,
});
