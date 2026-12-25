use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dutch-solitaire", "Dutch Solitaire", None);

pub fn dutch_solitaire() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 0.), (1., 0.));
    let cross = [(4., 0.), (6., 0.), (5., 1.), (4., 2.), (6., 2.)];
    shape.piles("foundation", Foundation, Layout::Pile, cross);
    let sides = row(3, (0., 1.25)).chain(row(3, (8., 1.25)));
    shape.piles("column", Tableau, Layout::FanDown, sides);
    shape.0.deal.push(DealStep::RanksToPiles {
        role: Foundation,
        ranks: vec![Rank::Ace; 5],
    });
    shape.deal(Tableau, vec![10; 6], 10);
    let round = Link::ANY.step(RankStep::AdjacentWrap);
    let either = Link::ANY.step(RankStep::Adjacent);
    let from = [Tableau, Waste];
    shape.singles(&from, Foundation, round, EmptyAccepts::None);
    shape.singles(&from, Tableau, either, EmptyAccepts::Any);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dutch_solitaire, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Five foundations that go up or down as you like, in a cross of Aces.",
        layout: "Five Aces start the foundations, set in a cross. Six columns hold ten open cards each. The other 39 cards are the stock.",
        objective: "Bring all cards to the five foundations. Build them up or down whatever the suit, and turn round as often as you like. King and Ace are neighbours there.",
        tip: "A foundation can turn round at any card, so there is nearly always a way on. Use the columns to line up long runs.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "up or down", "any suit", "single pass"],
});
