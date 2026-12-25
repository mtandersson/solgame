use super::builders::{in_suit, row, tree};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Tableau, Waste};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("napoleon-takes-moscow", "Napoleon Takes Moscow", None);

pub fn napoleon_takes_moscow() -> Arc<GameSpec> {
    let mut shape = tree(IDENTITY);
    shape.waste(2, (0., 0.), (1., 0.));
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (2., 0.)));
    shape.deal(Reserve, vec![1; 16], 1);
    shape.deal(Tableau, vec![4; 8], 4);
    let down = in_suit(RankStep::Descending);
    let kings = EmptyAccepts::Rank(Rank::King);
    shape.singles(&[Tableau, Waste, Reserve], Tableau, down, kings);
    shape.play_home(&[Tableau, Waste, Reserve]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, napoleon_takes_moscow, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Fight your way through sixteen crossed cards in the middle.",
        layout: "Sixteen open cards lie across each other in the middle. Eight columns of four open cards stand beside them. The other 56 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "Build the columns down in suit, one card at a time. Only a King can fill an empty column.",
            "A card in the middle can be played once no other card lies across it. Nothing is put on it.",
        ],
        tip: "The lowest card in the middle locks all the others. Make a place for it first.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "two redeals"],
    navigation: Navigation::Piles,
});
