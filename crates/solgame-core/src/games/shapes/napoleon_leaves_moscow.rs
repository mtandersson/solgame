use super::builders::{in_suit, row, tree};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Tableau, Waste};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("napoleon-leaves-moscow", "Napoleon Leaves Moscow", None);

pub fn napoleon_leaves_moscow() -> Arc<GameSpec> {
    let mut shape = tree(IDENTITY);
    shape.waste(2, (0., 0.), (1., 0.));
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (2., 0.)));
    shape.deal(Reserve, vec![1; 16], 1);
    shape.deal(Tableau, vec![5; 8], 5);
    let down = in_suit(RankStep::Descending);
    let kings = EmptyAccepts::Rank(Rank::King);
    shape.singles(&[Tableau, Waste, Reserve], Tableau, down, kings);
    shape.play_home(&[Tableau, Waste, Reserve]);
    shape.runs_between_columns();
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, napoleon_leaves_moscow, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Napoleon Takes Moscow with whole runs on the move and longer columns.",
        layout: "Sixteen open cards lie across each other in the middle. Eight columns of five open cards stand beside them. The other 48 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "Build the columns down in suit, and move runs in suit together. Only a King or a run headed by one can fill an empty column.",
            "A card in the middle can be played once no other card lies across it. Nothing is put on it.",
        ],
        tip: "Runs in suit move together, so build them long before you open a column for a King.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "two redeals"],
    navigation: Navigation::Piles,
});
