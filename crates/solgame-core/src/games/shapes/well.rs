use super::builders::{in_suit, row, Shape};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Stock, Tableau, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("well", "Well", None);

pub fn well() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.piles("stock", Stock, Layout::Pile, [(0., 0.)]);
    let wastes = [(1., 0.), (0., 1.25), (1., 1.25), (0., 2.5), (1., 2.5)];
    shape.piles("waste", Waste, Layout::Pile, wastes);
    let corners = [(3.5, 0.5), (3.5, 3.5), (6.5, 0.5), (6.5, 3.5)];
    shape.homes(Rank::King, RankStep::DescendingWrap, 26, corners);
    let walls = shape.piles(
        "wall",
        Tableau,
        Layout::Pile,
        [(3., 2.), (5., 0.), (7., 2.), (5., 4.)],
    );
    let depths = shape.piles(
        "well",
        Reserve,
        Layout::Pile,
        [(4., 2.), (5., 1.), (6., 2.), (5., 3.)],
    );
    for (&wall, &depth) in walls.iter().zip(&depths) {
        shape.refilled_by(wall, vec![depth]);
    }
    let aside = shape.piles("aside", Tableau, Layout::Pile, row(1, (0.5, 4.)));
    shape.0.zones[aside[0].index()].empty_override = Some(EmptyAccepts::Rank(Rank::Ace));
    shape.deal(Reserve, vec![10; 4], 10);
    shape.deal(Tableau, vec![1, 1, 1, 1, 0], 1);
    let up = in_suit(RankStep::AscendingWrap);
    shape.singles(&[Tableau, Waste, Reserve], Tableau, up, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste, Reserve]);
    shape.0.deal_row = Some(DealRowRule {
        to: Waste,
        require_no_empty: false,
        width: DealRowWidth::OneFewerEachPass,
        per_pile: 1,
        redeals: 4,
    });
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, well, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Four deep piles behind four walls, and one waste fewer each time round.",
        layout: "Four piles of ten open cards form the well, and one open card lies on the wall outside each. A place beside the well starts empty. The other 60 cards are the stock.",
        objective: "Build four foundations down in suit from King to Ace and then once more from King to Ace.",
        stock: "Deal one card onto each of the five wastes. When the stock is empty, turn all wastes over and go on with one waste fewer. There are four redeals.",
        moves: &[
            "Build the walls up in suit, one card at a time. An Ace goes on a King.",
            "An empty wall takes the top card of the pile behind it at once. When that pile is empty, any card can go there.",
            "The top card of each pile in the well can go to a wall or a foundation.",
            "The place beside the well takes an Ace and builds up in suit like the walls.",
        ],
        tip: "Walls build up while the foundations go down, so a long wall comes home in one go.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "four redeals"],
    navigation: Navigation::Piles,
});
