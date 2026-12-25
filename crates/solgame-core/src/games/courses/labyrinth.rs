use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("labyrinth", "Labyrinth", None);

pub fn labyrinth() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 1);
    shape.piles("stock", Stock, Layout::Pile, [(0., 0.)]);
    let homes = shape.homes(Rank::Ace, RankStep::Ascending, 13, row(4, (4., 0.)));
    shape.start_homes(&homes, Rank::Ace);
    shape.piles("tableau", Tableau, Layout::FanDown, row(8, (0., 1.25)));
    let mut spec = shape.0;
    spec.deal
        .extend([DealStep::one_each(Tableau), DealStep::REST]);
    let up = Link::ANY.step(RankStep::Ascending).suits(SuitRule::Same);
    let ace = EmptyAccepts::Rank(Rank::Ace);
    spec.rules = vec![MoveRule::single(Tableau, Foundation, up, ace)];
    spec.refill = Some(RefillRule::one(Stock, Tableau));
    spec.deal_row = Some(DealRowRule::to(Tableau));
    spec.course = Some(Course::BothEnds);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, labyrinth, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Cards leave the columns at both ends, and nothing is built on them.",
        layout: "The four Aces start the foundations. Eight open cards lie under them, and the other 40 cards are the stock.",
        objective: "Build the four foundations up in suit from Ace to King.",
        stock: "Deal one open card to the end of each column. The last row can be short. There is no redeal.",
        moves: &[
            "The last card of a column can go to its foundation. So can the first one, whatever lies on it.",
            "Cards never move from one column to another.",
            "A column that becomes empty gets a card from the stock at once.",
        ],
        tip: "There is not much to choose, except when to deal. Play all you can first, because each row covers eight cards.",
    },
    difficulty: Difficulty::Hard,
    tags: &["both ends", "stock rows", "quick"],
});
