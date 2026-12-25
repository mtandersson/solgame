use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};
use ZoneRole::{Cell, Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("twilight-zone", "Twilight Zone", None);

pub fn twilight_zone() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(1, (0., 0.), (1., 1.25));
    let alternating = Link {
        rank: RankStep::Ascending,
        ..Link::DOWN_ALTERNATING
    };
    let homes = row(4, (3., 0.)).chain(row(4, (3., 1.)));
    for home in shape.homes(Rank::Ace, RankStep::Ascending, 13, homes) {
        let home = &mut shape.0.zones[home.index()];
        home.fixed_suit = None;
        home.onto_override = Some(alternating);
    }
    let columns = shape.piles("column", Tableau, Layout::Pile, row(4, (3., 2.25)));
    let reserves = shape.piles("reserve", Reserve, Layout::Pile, row(4, (3., 3.5)));
    let next = shape.piles("next", Cell, Layout::Pile, [(1., 0.)])[0];
    shape.0.zones[next.index()].capacity = Some(1);
    // A gap in a column is filled first, then the one that this leaves.
    let (stock, waste) = (ZoneId(0), ZoneId(1));
    for (&column, &reserve) in columns.iter().zip(&reserves) {
        shape.refilled_by(column, vec![reserve]);
        shape.refilled_by(reserve, vec![waste, next]);
    }
    shape.refilled_by(next, vec![stock]);
    for role in [Tableau, Reserve, Cell] {
        let count = shape.0.zones_of(role).len();
        shape.deal(role, vec![1; count], 1);
    }
    let from = [Tableau, Reserve, Cell];
    shape.singles(&from, Tableau, Link::DOWN_ALTERNATING, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Cell]);
    debug_assert_eq!(shape.0.zones_of(Foundation).len(), 8);
    shape.0.course = Some(Course::OpenCard);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, twilight_zone, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "A card that goes on the waste is out of reach until a reserve calls it back.",
        layout: "Four columns and four reserves below them start with one open card each. The next card of the stock always lies open beside it. The other 95 cards are the stock.",
        objective: "Build the foundations up in alternating colours from Ace to King.",
        stock: "Press the stock to put the open card on the waste and turn up the next one. When both are used up, the waste can be turned over once.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. Only the top card can be seen.",
            "The open card beside the stock can go to a column or a foundation. The cards on the waste cannot be played.",
            "A card from a reserve can go to a column, but not to a foundation.",
            "An empty column takes the card from the reserve below it at once. An empty reserve takes the top card of the waste, or the open card beside the stock if there is none.",
        ],
        tip: "Remember what lies under the columns. A column that is easy to empty brings back cards from the waste.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "alternating colours", "one redeal"],
    navigation: Navigation::Piles,
});
