use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eiffel-tower", "Eiffel Tower", None);

pub fn eiffel_tower() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    let levels = [(1, 2.), (2, 1.5), (3, 1.), (4, 0.5), (5, 0.), (5, 0.)];
    let level = |(at, (count, x))| row(count, (x, f32::from(at)));
    let tower = (0_u8..).zip(levels).flat_map(level);
    shape.piles("tower", Tableau, Layout::Pile, tower);
    shape.waste(0, (7., 2.), (6., 2.));
    shape.0.deal = vec![DealStep::one_each(Tableau), DealStep::one_each(Waste)];
    let fourteen = Link::ANY.step(RankStep::MakesFourteen);
    shape.singles(&[Waste], Tableau, fourteen, EmptyAccepts::None);
    shape.0.win = WinRule::AllCardsIn(Tableau);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eiffel_tower, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Build the tower with cards that make fourteen.",
        layout: "Twenty open cards form the tower. One open card lies beside the stock of 83.",
        objective: "Bring all cards of the stock to the tower.",
        moves: &[
            "Put the top card of the waste on a card of the tower if the two make fourteen, whatever the suits. A King goes on an Ace, a Queen on a 2, a Jack on a 3 and a 7 on a 7.",
            "Then the new card is the one to cover. Cards on the tower do not move.",
        ],
        tip: "Where a card fits in several places, cover a rank that the tower has more than once.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "fourteen", "tower", "single pass"],
});
