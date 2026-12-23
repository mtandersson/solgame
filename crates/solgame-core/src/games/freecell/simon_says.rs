use std::sync::Arc;

use super::spidercells::freecell_columns;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, RankStep};
use crate::games::spider::table::{Finish, Table, ANY_SUIT, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simon-says", "Simon Says", None);

pub fn simon_says() -> Arc<GameSpec> {
    Table {
        onto: Link {
            rank: RankStep::DescendingWrap,
            ..ANY_SUIT
        },
        run: Link {
            rank: RankStep::DescendingWrap,
            ..SAME_SUIT
        },
        finish: Finish::Columns(SAME_SUIT),
        cells: 2,
        ..Table::spider(1, freecell_columns())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simon_says, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Simple Simon with two cells and no foundations.",
        layout: "All 52 cards lie open in eight columns: four of seven cards and four of six. The two cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Build in suit whenever you can. A run of mixed suits has to be taken apart one card at a time.",
        objective: "Sort the cards into four columns, each from King down to Ace in one suit.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits. A King goes on an Ace.",
            "Move several cards together only if they are an ordered run of one suit.",
            "An empty column takes any card or movable run.",
            "Each cell holds one card of any kind.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["no foundations", "any suit", "two cells"],
    navigation: Navigation::Piles,
});
