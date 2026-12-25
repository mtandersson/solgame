use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("circle-eight", "Circle Eight", None);

pub fn circle_eight() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 1);
    shape.waste(1, (1.5, 1.5), (2.5, 1.5));
    let ring = [
        (1., 0.),
        (2., 0.),
        (3., 0.),
        (4., 1.5),
        (3., 3.),
        (2., 3.),
        (1., 3.),
        (0., 1.5),
    ];
    shape.piles("tableau", Tableau, Layout::Pile, ring);
    let mut spec = shape.0;
    spec.deal = vec![DealStep::one_each(Tableau), DealStep::REST];
    let up = Link::ANY.step(RankStep::AscendingWrap);
    spec.rules = vec![MoveRule::single(Waste, Tableau, up, EmptyAccepts::None)];
    spec.win = WinRule::AllCardsIn(Tableau);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, circle_eight, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Eight piles in a ring that take every card of the deck.",
        layout: "Eight open cards lie in a ring. The other 44 cards are the stock.",
        objective: "Bring all 52 cards to the eight piles of the ring. There are no foundations.",
        tip: "Where two piles want the same card, think of what comes next. In the second round you know the order of the waste.",
        moves: &[
            "Build the piles up by rank, whatever the suits. An Ace goes on a King.",
            "Only the top card of the waste can be played. Cards in the ring stay where they are.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["ring", "ace on king", "one redeal", "quick"],
});
