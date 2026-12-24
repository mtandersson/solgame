use std::sync::Arc;

use super::builders::{home, link, one};
use super::two_way::{columns, finished, kind, table, Supply, BY_TWO};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, GameSpec, Link, RankStep, RefillRule, SuitRule, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carousel", "Carousel", None);

pub fn carousel() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(0),
        [
            kind(2, Rank::Two, BY_TWO, 6).empty(),
            kind(2, Rank::Three, BY_TWO, 5).empty(),
        ],
    );
    spec.left_out = vec![Rank::King];
    let aces = Link {
        colour: ColourRule::Alternating,
        ..link(RankStep::Equal, SuitRule::Any)
    };
    // In front of the evens, so that the odds have a row of their own.
    let first = spec.zones_of(Foundation)[0].index();
    let mut shared = home(0, Rank::Ace, aces, 8, (2, 0));
    shared.name = "aces".into();
    spec.zones.insert(first, shared);
    columns(&mut spec, 8, 8, 4, 4);
    let down = link(RankStep::Descending, SuitRule::Same);
    for from in [Tableau, Waste] {
        spec.rules.push(one(from, Tableau, down));
    }
    spec.refill = Some(RefillRule {
        count: 4,
        from: Waste,
        to: Tableau,
        fallback: Some(Stock),
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carousel, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Even and odd cards go home apart, and all the Aces share one foundation.",
        layout: "The two decks have no Kings. Eight columns hold four open cards each. The other 64 cards are the stock.",
        tip: "Clear a column when the waste holds four cards or more. With fewer you waste part of the refill.",
        objective: "Build eight foundations up from Two to Queen and eight from Three to Jack, two ranks at a time and in suit. All eight Aces go on one more foundation, red and black in turn.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "rank steps", "no kings", "single pass"],
    navigation: Navigation::Piles,
});
