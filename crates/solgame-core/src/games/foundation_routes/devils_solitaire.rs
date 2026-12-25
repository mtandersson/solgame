use super::two_way::filled_from;
use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("devils-solitaire", "Devil's Solitaire", None);

pub fn devils_solitaire() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(2, (0., 0.), (0., 1.25));
    let markers = shape.piles("reserve", Reserve, Layout::Pile, row(8, (1.5, 0.)));
    let homes = shape.piles("foundation", Foundation, Layout::Pile, row(8, (1.5, 1.25)));
    for (at, &home) in homes.iter().enumerate() {
        shape.0.zones[markers[at].index()].capacity = Some(1);
        let zone = &mut shape.0.zones[home.index()];
        zone.capacity = Some(13);
        zone.foundation_indicator = Some(FoundationIndicator {
            source: markers[at],
        });
        zone.opens_after = at.checked_sub(1).map(|before| homes[before]);
    }
    shape.piles("column", Tableau, Layout::Pile, row(8, (1.5, 2.75)));
    shape.deal(Reserve, vec![1; 8], 1);
    shape.deal(Tableau, vec![1; 8], 1);
    let up = Link::ANY.step(RankStep::AscendingWrap);
    shape.singles(
        &[Tableau, Waste, Reserve],
        Foundation,
        up,
        EmptyAccepts::Any,
    );
    shape.0.refill = filled_from(Waste, Some(Stock));
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, devils_solitaire, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Calculation,
    rules: RuleText {
        summary: "One foundation after the other, and each has to end with the card that waits above it.",
        layout: "Eight open cards wait above eight empty foundations. Eight columns hold one open card each. The other 88 cards are the stock.",
        objective: "Fill the eight foundations from left to right, thirteen cards each. The card above a foundation is its last one.",
        moves: &[
            "Only the first foundation that is not full takes cards. It starts one rank above the card that waits over it, an Ace over a King, and goes up whatever the suits, with the Ace after the King.",
            "The cards in the columns and the top card of the waste can go to that foundation. The thirteenth card has to be the one above it.",
            "There is no building on the columns. An empty one takes the top card of the waste at once, or the next card of the stock if the waste is empty.",
        ],
        tip: "Only one foundation takes cards at a time. Keep an eye on the ranks that will be hard to find for it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "indicators", "one foundation at a time", "two redeals"],
});
