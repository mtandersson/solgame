use std::sync::Arc;

use super::builders::link;
use super::builders::one;
use super::two_way::{
    columns, filled_from, finished, kind, onto_columns, reserves, table, Supply, GAPS_ONLY,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("deuces-and-queens", "Deuces and Queens", None);

pub fn deuces_and_queens() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};
    let near = link(RankStep::AdjacentWrap, SuitRule::Any);
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            kind(1, Rank::Two, RankStep::AscendingWrap, 13).empty(),
            kind(1, Rank::Queen, RankStep::DescendingWrap, 13).empty(),
        ],
    );
    for home in spec.zones.iter_mut().filter(|zone| zone.role == Foundation) {
        home.fixed_suit = None;
        home.onto_override = home
            .onto_override
            .map(|onto| link(onto.rank, SuitRule::Any));
    }
    reserves(&mut spec, 3, 13, 13);
    columns(&mut spec, 4, 4, 1, 1);
    for source in [Tableau, Reserve, Waste, Foundation] {
        spec.rules
            .push(onto_columns(source, near, EmptyAccepts::None));
    }
    spec.rules.push(one(Foundation, Foundation, GAPS_ONLY));
    spec.refill = filled_from(Stock, None);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, deuces_and_queens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Aces and Kings with a third reserve and columns that build up or down.",
        layout: "Three open reserves hold thirteen cards each, and four columns hold one open card each. The other 61 cards are the stock, and the foundations start empty.",
        tip: "Cards can cross from a foundation that goes up to one that goes down, or back to a column. Use that to let buried reserve cards out.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "foundation transfers"],
    navigation: Navigation::Piles,
});
