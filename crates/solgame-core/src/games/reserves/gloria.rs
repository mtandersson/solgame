use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape, NEVER};
use ZoneRole::{Cell, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gloria", "Gloria", None);

pub fn gloria() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    let down = row(8, (2., 1.));
    let down = shape.homes(Rank::King, RankStep::Descending, 13, down);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (2., 0.)));
    for cell in shape.piles("cell", Cell, Layout::Pile, [(0., 0.), (11., 0.)]) {
        shape.0.zones[cell.index()].capacity = Some(1);
    }
    let columns = row(12, (0., 2.25)).chain(row(12, (0., 4.)));
    shape.piles("column", Tableau, Layout::FanDown, columns);
    shape.start_homes(&down, Rank::King);
    shape.deal(Tableau, vec![4; 24], 4);
    shape.singles(&[Tableau], Cell, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Cell]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gloria, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Sixteen foundations and only two cells.",
        layout: "The eight Kings start eight foundations. The other 96 cards lie open in 24 columns of four.",
        objective: "Build eight foundations up in suit from Ace and eight down in suit from King. You win when all cards are on the foundations, however many each of them holds.",
        moves: &[
            "The last card of each column can go to a foundation or to a cell. Nothing is put on the columns.",
            "Each of the two cells holds one card, which can only go on to a foundation.",
        ],
        tip: "Every card has four places to go to. Look for the Aces and the Queens first, and keep one cell empty.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "open", "cells", "both ways", "no stock"],
    navigation: Navigation::Piles,
});
