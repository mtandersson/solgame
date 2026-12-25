use crate::games::prelude::*;
use crate::games::shapes::builders::{column, in_suit, row, Shape, NEVER};
use ZoneRole::{Cell, Reserve, Stock, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("saxony", "Saxony", None);

pub fn saxony() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.piles("stock", Stock, Layout::Pile, [(0., 0.)]);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (1.5, 0.)));
    let columns = row(8, (1.5, 1.25));
    shape.piles("column", Tableau, Layout::FanDown, columns);
    let left = column(4, (0., 1.25));
    shape.piles("reserve", Reserve, Layout::Pile, left);
    for cell in shape.piles("cell", Cell, Layout::Pile, column(4, (10., 1.25))) {
        shape.0.zones[cell.index()].capacity = Some(1);
    }
    for role in [Tableau, Reserve, Cell] {
        let count = shape.0.zones_of(role).len();
        shape.deal(role, vec![1; count], 1);
    }
    let down = in_suit(RankStep::Descending);
    shape.singles(&[Tableau, Reserve, Cell], Reserve, down, EmptyAccepts::Any);
    shape.singles(&[Tableau, Reserve], Cell, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Reserve, Cell]);
    shape.0.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
        redeals: 0,
    });
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, saxony, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Eleven rows cover the columns, and all building is done at the side.",
        layout: "Eight columns, four reserves at the left and four cells at the right start with one open card each. The other 88 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Deal one card onto each of the eight columns. There is no redeal.",
        moves: &[
            "The last card of each column can be played. Nothing is put on the columns, and an empty one waits for the next deal.",
            "Build the reserves at the left down in suit, one card at a time. An empty reserve takes any card.",
            "Each cell at the right holds one card of any kind.",
        ],
        tip: "Do not deal before every reserve and cell has earned its place. There are eleven deals to come.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "cells", "no redeal"],
    navigation: Navigation::Piles,
});
