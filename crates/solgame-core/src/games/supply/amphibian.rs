use super::builders::piles;
use super::waste_heaps::{heaps, UP};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("amphibian", "Amphibian", None);

pub fn amphibian() -> Arc<GameSpec> {
    let mut spec = heaps(IDENTITY, 2, 5, UP);
    spec.zones.retain(|zone| zone.role != Waste);
    let hand = (0..4).map(|i| (i, 0));
    spec.zones.extend(piles(Reserve, "reserve", hand, Some(1)));
    for rule in spec.rules.iter_mut().filter(|rule| rule.from == Waste) {
        rule.from = Reserve;
    }
    spec.deal[0] = DealStep::one_each(Reserve);
    if let Some(refill) = &mut spec.refill {
        refill.to = Reserve;
    }
    spec.course = Some(Course::HandByHand);
    lay_out(&mut spec, Foundation, row(8, (2., 0.)));
    lay_out(&mut spec, Tableau, row(5, (4., 1.25)));
    let hand = row(2, (0., 1.5)).chain(row(2, (0., 2.75)));
    lay_out(&mut spec, Reserve, hand);
    lay_out(&mut spec, Stock, row(1, (0., 0.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, amphibian, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four cards at a time to place on five heaps, in the order you like.",
        layout: "Four open cards lie beside five empty heaps. The other 100 cards are the stock, and eight foundations start empty.",
        objective: "Build eight foundations up from Ace to King, whatever the suits.",
        stock: "The next four cards are dealt as soon as all four open ones have been played. There is no redeal.",
        moves: &[
            "Each of the four open cards can go to any heap, whatever its rank and suit, or to a foundation.",
            "The top card of a heap can only go to a foundation.",
        ],
        tip: "You see four cards at a time. Put the highest ones down first, so that the lower ones lie on top of them.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "heaps", "four at a time"],
});
