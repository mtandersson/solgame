use std::sync::Arc;

use super::two_way_homes::{finish, table, with_stock};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, GatherOrder, GatherRule, RefillRule, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tournament", "Tournament", None);

pub fn tournament() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Stock, Tableau};
    let cells = DealStep::OneEachWithRank {
        role: Cell,
        ranks: vec![Rank::Ace, Rank::King],
    };
    let mut spec = with_stock(table(6), IDENTITY, cells);
    // Columns only give cards away.
    spec.rules.retain(|rule| rule.to != Tableau);
    spec.refill = Some(RefillRule {
        count: 4,
        from: Stock,
        to: Tableau,
        fallback: None,
    });
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![4; 6],
        order: GatherOrder::Columns,
        cells: false,
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tournament, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Eight cells are all you have: nothing can be built on the columns.",
        layout: "Each of the eight cells starts with one card, at least one of them an Ace or a King. Six open columns hold four cards each, and the other 72 cards are the stock.",
        stock: "Deal four open cards onto each column, one column after the other. When the stock is empty you may redeal, twice in all: the columns are picked up from left to right, each from its bottom card up, and dealt without a shuffle, four cards to a column. The rest becomes the new stock.",
        tip: "Keep some cells empty. Fill them with cards that you will soon be rid of, such as two that follow each other.",
        objective: "Build four suited foundations from Ace up to King and four from King down to Ace.",
        moves: &[
            "The last card of each column and every card in a cell can go to a foundation.",
            "The last card of a column can also go to an empty cell. Nothing can be put on the columns.",
            "A column that empties gets four new cards from the stock at once, while there are any.",
            "Where the two foundations of a suit meet, the top card of one can go to the other. Otherwise cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock", "no building", "eight cells", "two redeals"],
    navigation: Navigation::Piles,
}).also_called(&["Maréchal Saxe"]);
