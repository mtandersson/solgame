use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("right-and-left", "Right and Left", None);

pub fn right_and_left() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.piles("stock", Stock, Layout::Pile, [(0.5, 1.5)]);
    shape.piles("pile", Tableau, Layout::Pile, row(2, (0., 0.)));
    shape.piles("discard", Discard, Layout::Pile, [(3., 0.)]);
    shape.0.deal = vec![DealStep::one_each(Tableau)];
    shape.0.deal_row = Some(DealRowRule::to(Tableau));
    shape.0.gather = Some(GatherRule {
        redeals: GatherRule::NO_LIMIT,
        heights: vec![1; 2],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    shape.0.pair = Some(PairRule {
        matching: PairMatch::EqualRank,
        reach: PairReach::Any,
        single: SingleRemoval::Never,
        from: vec![Tableau],
        to: Discard,
    });
    shape.0.win = WinRule::AllCardsIn(Discard);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, right_and_left, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Pairs,
    rules: RuleText {
        summary: "Two piles, two cards at a time, and out they go when they match.",
        layout: "Two piles start with one open card each. The other 102 cards are the stock.",
        objective: "Remove all cards in pairs of the same rank.",
        stock: "Deal two cards at a time, one to each pile. When the stock is empty, the left pile and then the right one are taken up and dealt again from the bottom, without a shuffle. This may be done as often as you like.",
        moves: &[
            "Remove the top cards of the two piles if they have the same rank.",
        ],
        tip: "A match may be left lying on purpose. The cards then meet other partners in the next round.",
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "equal ranks", "unlimited redeals"],
});
