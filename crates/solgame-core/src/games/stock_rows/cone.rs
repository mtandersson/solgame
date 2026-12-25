use crate::games::prelude::*;
use crate::games::shapes::builders::{column, row, Shape};
use ZoneRole::{Foundation, Reserve, Stock, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cone", "Cone", None);

pub fn cone() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..Link::DOWN_ALTERNATING
    };
    let mut shape = Shape::new(IDENTITY, 2);
    shape.piles("stock", Stock, Layout::Pile, [(0., 0.)]);
    shape.piles("reserve", Reserve, Layout::Pile, column(4, (0., 1.)));
    shape.homes(Rank::Ace, RankStep::AscendingWrap, 26, column(4, (9., 0.)));
    shape.piles("column", Tableau, Layout::FanDown, row(7, (1.5, 0.)));
    shape.deal(Tableau, vec![1, 2, 3, 4, 3, 2, 1], 4);
    shape.singles(
        &[Tableau, Reserve, Foundation],
        Tableau,
        down,
        EmptyAccepts::Any,
    );
    shape.runs_between_columns();
    shape.play_home(&[Tableau, Reserve]);
    shape.0.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: true,
        width: DealRowWidth::LastRowTo(Reserve),
        per_pile: 1,
        redeals: 0,
    });
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cone, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Four foundations that go round twice, and columns that go on past the Ace.",
        layout: "Seven columns hold one, two, three, four, three, two and one open cards. The other 88 cards are the stock.",
        objective: "Build the four foundations up in suit, twice from Ace to King. The second Ace goes on the first King.",
        stock: "Deal one open card onto each column. Every column must hold a card first. There are twelve rows. The last four cards go beside the columns instead, one to each of four places, and can be played from there. No redeal.",
        moves: &[
            "Build the columns down in alternating colours. A King goes on an Ace. Cards in sequence move together.",
            "Any card or run can fill an empty column.",
            "The top card of a foundation can go back to a column where it fits.",
        ],
        tip: "You cannot deal while a column is empty. Use the gap first, and then put a card there that you do not mind covering.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "stock rows"],
    navigation: Navigation::Piles,
});
