use super::builders::{in_suit, row, Shape};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("princess-patience", "Princess Patience", None);

pub fn princess_patience() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (4.5, 4.25), (5.5, 4.25));
    let lines = || [0., 1., 2., 3.].into_iter();
    let homes = lines().flat_map(|y| row(2, (4.5, y)));
    let homes: Vec<_> = homes.collect();
    // Both foundations of a suit lie side by side.
    let sorted = [0, 2, 4, 6, 1, 3, 5, 7].map(|i| homes[i]);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, sorted);
    for (name, left, inwards) in [("left", 0., true), ("right", 7., false)] {
        let places = lines().flat_map(|y| row(4, (left, y)));
        let piles = shape.piles(name, Tableau, Layout::Pile, places);
        for line in piles.chunks(4) {
            for (at, pile) in line.iter().enumerate() {
                let nearer = if inwards {
                    &line[at + 1..]
                } else {
                    &line[..at]
                };
                shape.0.zones[pile.index()].blocked_by = nearer.to_vec();
            }
        }
    }
    shape.deal(Tableau, vec![1; 32], 1);
    let down = in_suit(RankStep::Descending);
    shape.singles(&[Tableau], Tableau, down, EmptyAccepts::None);
    shape.singles(&[Waste], Tableau, down, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste]);
    shape.0.course = Some(Course::BuildsOnCovered);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, princess_patience, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Two squares of cards, freed from the middle outwards.",
        layout: "Two squares of sixteen open cards each stand left and right of the eight empty foundations. The other 72 cards are the stock.",
        objective: "Build the eight foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "A card is free if no card lies in its line between it and the foundations.",
            "Build the piles down in suit, one card at a time. A pile that is not free takes cards too.",
            "An empty place takes a card only from the waste.",
        ],
        tip: "An emptied place next to the foundations frees the card behind it. Do not fill it again too soon.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "two squares", "same suit", "no redeal"],
});
