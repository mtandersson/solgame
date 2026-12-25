use super::builders::{column, in_suit, Shape};
use crate::games::prelude::*;
use ZoneRole::{Cell, Discard, Reserve, Tableau, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("casket", "Casket", None);

pub fn casket() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 0.), (1., 0.));
    shape.0.zones[1].capacity = Some(1);
    let jewels = shape.piles("jewels", Discard, Layout::Pile, [(4.5, 2.)]);
    let lid = [(2.5, 0.5), (3.5, 0.25), (4.5, 0.), (5.5, 0.25), (6.5, 0.5)];
    for pile in shape.piles("lid", Reserve, Layout::Pile, lid) {
        shape.0.zones[pile.index()].capacity = Some(1);
        shape.refilled_by(pile, jewels.clone());
    }
    let (left, right) = (3., 6.);
    let sides = [1.5, 2.5].into_iter().flat_map(|y| [(left, y), (right, y)]);
    let floor = [left, 4., 5., right].map(|x| (x, 3.5));
    shape.piles("casket", Tableau, Layout::Pile, sides.chain(floor));
    shape.piles("side", Cell, Layout::Pile, column(3, (0.5, 1.5)));
    for x in [8., 9.] {
        shape.homes(Rank::Ace, RankStep::Ascending, 13, column(4, (x, 0.)));
    }
    shape.deal(Discard, vec![13], 0);
    for role in [Reserve, Tableau] {
        shape.0.deal.push(DealStep::RowsSendingHome {
            role,
            rows: 1,
            sent: SentHome::AfterRowRefilled,
        });
    }
    let down = in_suit(RankStep::Descending);
    shape.singles(&[Tableau, Waste, Cell], Tableau, down, EmptyAccepts::Any);
    shape.singles(&[Reserve], Tableau, down, EmptyAccepts::None);
    shape.singles(&[Waste], Cell, Link::ANY, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste, Cell, Reserve]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, casket, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Take the jewels out of the casket, one at a time, over its lid.",
        layout: "Thirteen hidden cards, the jewels, lie inside a casket. Its lid is five open cards and its body eight. An Ace that turns up in the deal, and any card that follows it, goes to a foundation, and the next card takes its place. Three piles at the left start empty, and the rest is the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card and play it before you turn the next. There is no redeal.",
        moves: &[
            "Build the piles in the body down in suit, one card at a time. An empty pile takes any card except one from the lid.",
            "A card from the lid goes to a foundation or onto a card in the body. The next jewel takes its place at once.",
            "The turned card can go on any of the three piles at the left. Their top cards can go to the body or to a foundation.",
        ],
        tip: "Keep one of the three piles for high cards. They wait the longest.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "hidden cards", "no redeal"],
    navigation: Navigation::Piles,
});
