use super::builders::{in_suit, row, Shape, NEVER};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("zodiac", "Zodiac", None);

pub fn zodiac() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 2.5), (1., 2.5));
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(4, (2., 1.25)));
    shape.homes(Rank::King, RankStep::Descending, 13, row(4, (6., 1.25)));
    let signs = row(12, (0., 0.)).chain(row(12, (0., 3.75)));
    shape.piles("tableau", Tableau, Layout::Pile, signs);
    for cell in shape.piles("cell", Cell, Layout::Pile, row(8, (2.5, 2.5))) {
        shape.0.zones[cell.index()].capacity = Some(1);
    }
    shape.deal(Cell, vec![1; 8], 1);
    shape.deal(Tableau, vec![1; 24], 1);
    let beside = in_suit(RankStep::Adjacent);
    shape.singles(&[Waste, Cell, Tableau], Tableau, beside, EmptyAccepts::None);
    shape.singles(&[Waste], Cell, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Cell]);
    shape.0.stock = Some(StockPolicy::new(1, Redeals::Unlimited));
    shape.0.course = Some(Course::StockFirst);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, zodiac, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "First all cards find a place among the signs, and only then do they go home.",
        layout: "Twenty-four open piles, the signs, lie in two rows. The eight cells of the equator between them hold one open card each. The other 72 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King, and four down in suit from King to Ace.",
        stock: "Turn one card at a time to the waste. You can turn the waste over as often as you like.",
        moves: &[
            "Build the signs up or down in suit with cards from the waste and the equator, one card at a time. An empty sign stays empty.",
            "An empty cell of the equator takes a card from the waste.",
            "Once the stock and the waste are empty, the foundations open. From then on cards can also go from one sign to another.",
        ],
        tip: "Turning back is easy while the stock lasts, but piles that go up and down in turn cannot be played home later.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "up and down in suit", "unlimited redeals", "two halves"],
});
