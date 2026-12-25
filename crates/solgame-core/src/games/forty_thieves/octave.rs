use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};
use ZoneRole::{Stock, Tableau, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("octave", "Octave", None);

pub fn octave() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.piles("stock", Stock, Layout::Pile, [(0., 3.75)]);
    shape.piles("waste", Waste, Layout::Pile, row(8, (1., 3.75)));
    shape.0.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    let homes = shape.homes(Rank::Ace, RankStep::Ascending, 10, row(8, (0.5, 0.)));
    shape.start_homes(&homes, Rank::Ace);
    shape.piles("column", Tableau, Layout::FanDown, row(8, (0.5, 1.)));
    shape.deal(Tableau, vec![3; 8], 3);
    let both = [Tableau, Waste];
    shape.singles(&both, Tableau, Link::DOWN_ALTERNATING, EmptyAccepts::Any);
    shape.play_home(&both);
    shape.0.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Waste,
        fallback: None,
    });
    shape.0.course = Some(Course::OpensWastes);
    shape.0.win = WinRule::CountIn {
        role: ZoneRole::Foundation,
        count: 80,
    };
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, octave, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "In the last round, eight cards of the stock are open to you at a time.",
        layout: "The eight Aces start the foundations. Eight columns hold three open cards each. The other 72 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to Ten. You win when all of them are full. The Jacks, Queens and Kings stay on the table.",
        stock: "Turn one card at a time to the first waste. When the stock is empty, turn the waste over once. Then the stock deals one card to each of the eight wastes and fills each one again as soon as it is empty.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. An empty column takes any card.",
        ],
        tip: "Put the court cards together in a few columns, so that they do not block the wastes in the last round.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "open", "one redeal"],
    navigation: Navigation::Piles,
});
