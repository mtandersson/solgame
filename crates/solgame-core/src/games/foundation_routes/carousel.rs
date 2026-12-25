use super::builders::{home, link, one};
use super::two_way::{columns, finished, kind, table, Supply, BY_TWO};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carousel", "Carousel", None);

pub fn carousel() -> Arc<GameSpec> {
    finished(wheel(IDENTITY, 2, 8))
}

/// Evens, odds and a shared home for the Aces, over columns that the waste fills up
/// again. Every column gets two cards and one more for each deck.
pub(super) fn wheel(identity: BuiltinIdentity, decks: u8, piles: u8) -> GameSpec {
    use ZoneRole::{Foundation, Stock, Tableau, Waste};
    let (per_suit, height) = (usize::from(decks), decks + 2);
    let mut spec = table(
        identity,
        decks,
        Supply::Waste(0),
        [
            kind(per_suit, Rank::Two, BY_TWO, 6).empty(),
            kind(per_suit, Rank::Three, BY_TWO, 5).empty(),
        ],
    );
    spec.left_out = vec![Rank::King];
    let aces = Link {
        colour: ColourRule::Alternating,
        ..link(RankStep::Equal, SuitRule::Any)
    };
    // In front of the evens, so that the odds have a row of their own.
    let first = spec.zones_of(Foundation)[0].index();
    let mut shared = home(0, Rank::Ace, aces, 4 * decks, (2, 0));
    shared.name = "aces".into();
    spec.zones.insert(first, shared);
    columns(&mut spec, piles, piles, height, height);
    let down = link(RankStep::Descending, SuitRule::Same);
    for from in [Tableau, Waste] {
        spec.rules.push(one(from, Tableau, down));
    }
    spec.refill = Some(RefillRule {
        count: height,
        from: Waste,
        to: Tableau,
        fallback: Some(Stock),
    });
    spec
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
