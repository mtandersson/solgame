use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("the-lucky-number", "The Lucky Number", None);

pub fn the_lucky_number() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (6., 0.), (7., 0.));
    let columns = (0..12_u8).map(|i| (f32::from(i % 4), f32::from(i / 4) * 1.25));
    let columns = shape.piles("column", Tableau, Layout::Pile, columns);
    let courts = shape.piles("court", Cell, Layout::Pile, row(3, (5.5, 1.5)));
    let ranks = [Rank::Jack, Rank::Queen, Rank::King];
    for (court, rank) in courts.into_iter().zip(ranks) {
        let zone = &mut shape.0.zones[court.index()];
        zone.capacity = Some(1);
        zone.empty_override = Some(EmptyAccepts::Rank(rank));
    }
    let discard = shape.piles("discard", Foundation, Layout::Pile, [(6.5, 3.)])[0];
    shape.0.zones[discard.index()].capacity = Some(104);
    shape.deal(Tableau, vec![4; columns.len()], 1);
    shape.0.deal.push(DealStep::one_each(Waste));
    let never = Link::ANY.step(RankStep::Never);
    shape.singles(&[Tableau, Waste], Cell, never, EmptyAccepts::Any);
    shape.0.collect = Some(CollectRule {
        from: Cell,
        to: Foundation,
        len: 3,
        link: Link::ANY,
        across: true,
    });
    shape.0.pair = Some(PairRule {
        matching: PairMatch::Sum(11),
        reach: PairReach::Any,
        single: SingleRemoval::Never,
        from: vec![Tableau, Waste],
        to: Foundation,
    });
    shape.0.refill = Some(RefillRule::one(Waste, Tableau).or(Stock));
    shape.0.course = Some(Course::SetFirst);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_lucky_number, CatalogDetails {
    desktop: DesktopProfile {
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::grid(Grid::Placed)
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pairs that make eleven, and Jack, Queen and King in threes.",
        layout: "Twelve piles hold four cards each with the top one open. One open card lies beside the stock of 55, and the three places for a Jack, a Queen and a King are empty.",
        objective: "Remove all cards.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Remove two open cards that make eleven, such as 7 and 4. An Ace counts as one.",
            "Bring a Jack, a Queen and a King to the three places. They leave together.",
            "While such a set is not complete, no card is turned and no empty pile is filled.",
            "Otherwise an empty pile gets the top card of the waste at once, or the next card of the stock if the waste is empty.",
        ],
        tip: "Once you have put down the first Jack, Queen or King, no new card comes until the set is complete. Check that the other two are within reach.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "eleven", "sets of three", "refilled piles"],
});
