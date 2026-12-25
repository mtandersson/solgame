use super::builders::link;
use super::builders::one;
use super::two_way::{
    columns, filled_from, finished, onto_columns, table, up_and_down, Supply, GAPS_ONLY,
};
use crate::games::prelude::*;
use ZoneRole::{Foundation, Stock, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("marshal", "Marshal", None);

pub fn marshal() -> Arc<GameSpec> {
    let homes = up_and_down().map(|kind| kind.empty());
    let mut spec = table(IDENTITY, 2, Supply::Rows, homes);
    columns(&mut spec, 24, 8, 1, 1);
    spec.refill = filled_from(Stock, None);
    spec.rules.push(onto_columns(
        Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::None,
    ));
    spec.rules.push(one(Foundation, Foundation, GAPS_ONLY));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, marshal, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty-four piles that build both ways, and foundations that can lend each other cards.",
        layout: "Twenty-four columns in three rows hold one open card each. The other 80 cards are the stock.",
        tip: "When the two foundations of a suit meet, move cards across to let the ones on the table in.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "up or down", "foundation transfers", "stock rows"],
    navigation: Navigation::Piles,
});
