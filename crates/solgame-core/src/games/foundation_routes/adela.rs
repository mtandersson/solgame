use super::builders::link;
use super::two_way::{columns, filled_from, finished, kind, onto_columns, table, Supply};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Foundation, Stock, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("adela", "Adela", None);

pub fn adela() -> Arc<GameSpec> {
    let courts = |rank| kind(2, rank, RankStep::Descending, 1).empty();
    let jacks = kind(2, Rank::Jack, RankStep::Descending, 11).empty();
    let homes = [jacks, courts(Rank::Queen), courts(Rank::King)];
    let mut spec = table(IDENTITY, 2, Supply::Rows, homes);
    let homes = spec.zones_of(Foundation);
    for (at, &home) in homes.iter().enumerate().skip(8) {
        spec.zones[home.index()].starts_over = Some(StartsOver {
            column: homes[at % 8],
            in_suit: true,
        });
    }
    columns(&mut spec, 9, 9, 1, 1);
    let places = (0..3_u8).flat_map(|line| row(8, (1., f32::from(line))));
    lay_out(&mut spec, Foundation, places);
    lay_out(&mut spec, Tableau, row(9, (0., 3.25)));
    spec.refill = filled_from(Stock, None);
    spec.rules.push(onto_columns(
        Tableau,
        link(RankStep::Ascending, SuitRule::Same),
        EmptyAccepts::Any,
    ));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, adela, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Eight Jacks go down to their Aces, and a Queen and a King take their place under each.",
        layout: "Nine columns hold one open card each. The other 95 cards are the stock. The foundations start empty.",
        objective: "Build eight foundations down in suit from Jack to Ace. The other sixteen take one Queen or one King each, once the Jack of that suit lies above them.",
        tip: "Jacks are the key: play one as soon as you can, since it also opens a place for a Queen and a King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "nine columns", "columns up", "stock rows"],
    navigation: Navigation::Piles,
});
