use super::builders::{column, in_suit, row, Shape, NEVER};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("heads-and-tails", "Heads and Tails", None);

pub fn heads_and_tails() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, column(4, (0., 0.)));
    shape.homes(Rank::King, RankStep::Descending, 13, column(4, (9., 0.)));
    let between = shape.piles("reserve", Reserve, Layout::Pile, row(8, (1., 1.75)));
    let rows = [
        ("head", 0., RankStep::Ascending),
        ("tail", 2.75, RankStep::Descending),
    ];
    for (name, y, step) in rows {
        let row = shape.piles(name, Tableau, Layout::FanDown, row(8, (1., y)));
        for (at, pile) in row.into_iter().enumerate() {
            // Its own reserve, or else the nearest one, first to the right.
            let mut sources: Vec<_> = (0..8_usize).collect();
            sources.sort_by_key(|&other| (other.abs_diff(at), other < at));
            let sources = sources.into_iter().map(|other| between[other]);
            shape.refilled_by(pile, sources.collect());
            shape.0.zones[pile.index()].onto_override = Some(in_suit(step));
        }
    }
    shape.deal(Reserve, vec![11; 8], 0);
    shape.deal(Tableau, vec![1; 16], 1);
    shape.singles(&[Tableau], Tableau, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Tableau]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, heads_and_tails, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Heads build up, tails build down, and hidden cards in between fill the gaps.",
        layout: "Eight open cards form the row of heads and eight the row of tails. Eight piles of eleven hidden cards lie between them.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        moves: &[
            "Build the heads up in suit and the tails down in suit, one card at a time.",
            "An empty place in either row takes the top card of the pile between them in the same column at once. If that pile is empty, the nearest one that has cards gives one.",
            "When all piles are used up, an empty place takes any card.",
        ],
        tip: "A card that moves to the other row can turn a whole run around. Use that to bring its first card out.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "both ways", "hidden cards", "no stock"],
    navigation: Navigation::Piles,
});
