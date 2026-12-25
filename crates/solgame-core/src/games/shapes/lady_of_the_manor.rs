use super::builders::{row, Shape};
use crate::games::prelude::*;
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("lady-of-the-manor", "Lady of the Manor", None);

pub fn lady_of_the_manor() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    for home in shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (0., 4.))) {
        let zone = &mut shape.0.zones[home.index()];
        zone.fixed_suit = None;
        zone.onto_override = Some(Link {
            rank: RankStep::Ascending,
            ..Link::ANY
        });
    }
    let left = [(0., 2.), (0., 1.)].into_iter();
    let arch = left.chain(row(8, (0., 0.))).chain([(7., 1.), (7., 2.)]);
    shape.piles("arch", Reserve, Layout::Pile, arch);
    shape.piles("column", Tableau, Layout::FanDown, row(4, (2., 1.)));
    shape.0.deal.push(DealStep::RanksToPiles {
        role: Foundation,
        ranks: vec![Rank::Ace; 8],
    });
    shape.deal(Tableau, vec![12; 4], 1);
    shape.0.deal.push(DealStep::RestByRank {
        role: Reserve,
        first: Rank::Two,
    });
    shape.play_home(&[Tableau, Reserve]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lady_of_the_manor, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Half the cards are sorted by rank in an arch. The other half has to be dug out.",
        layout: "The eight Aces start the foundations. Four columns hold twelve cards each, with only the last one open. The other 48 cards form an arch of twelve piles, one for each rank from Two to King.",
        objective: "Build the foundations up from Ace to King. Suits do not matter.",
        moves: &[
            "The last card of each column and the top card of each pile in the arch can go to a foundation. Nothing is put on them.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Play from the columns when you can choose. The arch can wait, since you know what is in it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "reserve", "any suit", "no stock"],
    navigation: Navigation::Piles,
});
