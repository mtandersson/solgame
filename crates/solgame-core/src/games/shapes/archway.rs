use super::builders::{row, Shape};
use crate::games::prelude::*;
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("archway", "Archway", None);

pub fn archway() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    let up = shape.homes(Rank::Ace, RankStep::Ascending, 13, row(4, (0.5, 4.5)));
    let down = shape.homes(Rank::King, RankStep::Descending, 13, row(4, (4.5, 4.5)));
    let left = [(0., 3.), (0., 1.5)].into_iter();
    let arch = left.chain(row(9, (0., 0.))).chain([(8., 1.5), (8., 3.)]);
    shape.piles("arch", Reserve, Layout::FanDown, arch);
    shape.piles("column", Tableau, Layout::FanDown, row(4, (2.5, 1.5)));
    shape.start_homes(&up, Rank::Ace);
    shape.start_homes(&down, Rank::King);
    shape.deal(Tableau, vec![12; 4], 12);
    shape.0.deal.push(DealStep::RestByRank {
        role: Reserve,
        first: Rank::Ace,
    });
    shape.play_home(&[Tableau, Reserve]);
    shape.0.loose_reserves = true;
    debug_assert_eq!(shape.0.zones_of(Foundation).len(), 8);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, archway, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "All cards are in sight. Clear four columns with the help of an arch sorted by rank.",
        layout: "An Ace and a King of each suit start the foundations. Four columns hold twelve open cards each. The other 48 cards form an arch of thirteen piles, one for each rank from Ace to King.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        moves: &[
            "The last card of each column can go to a foundation.",
            "Every card in the arch can go to a foundation, whatever lies on it.",
            "Nothing is put on the columns or the arch.",
        ],
        tip: "Each card has two places to go to. Follow the cards that lie deepest in the columns, and choose the way that reaches them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "open", "both ways", "no stock"],
    navigation: Navigation::Piles,
});
