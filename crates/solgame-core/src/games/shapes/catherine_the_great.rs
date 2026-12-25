use super::builders::{column, in_suit, Shape};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("catherine-the-great", "Catherine the Great", None);

pub fn catherine_the_great() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (3., 4.), (4., 4.));
    // The Queen of Hearts at the top and the King of Hearts in the middle.
    let queens = [
        (2.5, 1.),
        (4.5, 1.),
        (3.5, 0.),
        (2.5, 0.),
        (2.5, 2.),
        (4.5, 2.),
        (3.5, 1.),
        (4.5, 0.),
    ];
    let homes = shape.homes(Rank::Queen, RankStep::DescendingWrap, 13, queens);
    // One Heart goes the other way.
    let empress = &mut shape.0.zones[homes[6].index()];
    empress.empty_override = Some(EmptyAccepts::Rank(Rank::King));
    empress.onto_override = Some(in_suit(RankStep::AscendingWrap));
    for (home, suit) in homes.iter().zip(Suit::ALL.into_iter().cycle()) {
        let rank = if *home == homes[6] {
            Rank::King
        } else {
            Rank::Queen
        };
        shape.0.deal.push(DealStep::SpecificCard {
            role: Foundation,
            card: Card { rank, suit },
            face_up: true,
        });
    }
    let sides = column(5, (0., 0.)).chain(column(5, (7., 0.)));
    let (stock, waste) = (ZoneId(0), ZoneId(1));
    for pile in shape.piles("tableau", Tableau, Layout::Pile, sides) {
        shape.refilled_by(pile, vec![waste, stock]);
    }
    shape.deal(Tableau, vec![1; 10], 1);
    let up = Link::ANY.step(RankStep::AscendingWrap);
    shape.singles(&[Tableau, Waste], Tableau, up, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, catherine_the_great, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Seven Queens and a King around the throne.",
        layout: "Seven Queens and the King of Hearts start the foundations. Five piles of one open card stand on either side. The other 86 cards are the stock.",
        objective: "Build each foundation down in suit from the Queen to the Ace, and end with the King. The King of Hearts goes the other way: Ace, Two and up to the Queen.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the ten piles up by rank, whatever the suits, one card at a time. An Ace goes on a King.",
            "The top card of a pile or the waste can go to a foundation.",
            "An empty pile takes the top card of the waste at once, or the next card of the stock if the waste is empty.",
        ],
        tip: "Most suits go home downwards, so build the piles upwards with the high cards on top.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "automatic refills", "no redeal"],
});
