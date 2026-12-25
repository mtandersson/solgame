use super::builders::{row, Shape, NEVER};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("grandmammas-patience", "Grandmamma's Patience", None);

pub fn grandmammas_patience() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    let mut homes = shape.homes(Rank::Ace, RankStep::DescendingWrap, 13, row(4, (7., 0.)));
    let down = homes.len();
    homes.extend(shape.homes(Rank::Ace, RankStep::AscendingWrap, 13, row(4, (7., 1.25))));
    for (i, home) in homes.iter().enumerate() {
        shape.0.zones[home.index()].empty_override = Some(if i < down {
            EmptyAccepts::InitialFoundationBase
        } else {
            EmptyAccepts::AfterInitialBase
        });
    }
    let next = shape.piles("next", Reserve, Layout::Pile, [(0., 0.5)]);
    for cell in shape.piles("cell", Cell, Layout::Pile, row(4, (2., 0.5))) {
        shape.0.zones[cell.index()].capacity = Some(1);
    }
    let places = row(11, (0., 2.5)).chain(row(11, (0., 4.)));
    for pile in shape.piles("tableau", Tableau, Layout::FanDown, places) {
        shape.0.zones[pile.index()].capacity = Some(2);
        shape.refilled_by(pile, next.clone());
    }
    shape.0.deal = vec![DealStep::FirstCardToSuitPile { role: Foundation }];
    shape.deal(Tableau, vec![1; 22], 1);
    shape.deal(Reserve, vec![81], 1);
    let any = Link::ANY.step(RankStep::Any);
    shape.singles(&[Reserve, Cell], Tableau, any, EmptyAccepts::Any);
    shape.singles(&[Reserve, Tableau], Cell, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Reserve, Cell, Tableau]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grandmammas_patience, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Calculation,
    rules: RuleText {
        summary: "The next card is always in sight and has to find a place at once.",
        layout: "One card starts the first foundation. Twenty-two columns in two rows hold one open card each. The other 81 cards form a pile with its top card open, and the four cells are empty.",
        objective: "The first card gives the rank at which four foundations start. They are built down in suit. The other four start on the next higher rank and are built up in suit. Ace and King are neighbours.",
        stock: "There is no stock. The top card of the pile at the left lies open and has to be played before you see the next one.",
        moves: &[
            "The open card can go to a foundation, to a cell, or on a column that holds only one card, whatever its rank.",
            "The top cards of the columns can go to a foundation or a cell, but not to another column.",
            "A cell holds one card. It can go to a foundation or on a column of one card.",
            "An empty column takes the next card of the pile at once.",
        ],
        tip: "Each column takes one more card. Put it on one that goes home later, and save the cells for the end.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "two-card columns", "four cells", "both ways"],
});
