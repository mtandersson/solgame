use std::sync::Arc;

use super::table::{Feed, Table, ALTERNATING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, Redeals, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("swiss", "Swiss", None);

pub fn swiss() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingAceHigh,
        ..ALTERNATING
    };
    let once = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(0),
    };
    Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![1, 2, 3, 4, 5, 4, 3, 2, 1],
            face_up_tail: 1,
        }],
        onto: down,
        run: down,
        empty: EmptyAccepts::Rank(Rank::Ace),
        base: Rank::Two,
        ..Table::new(1, 9, once)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, swiss, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with a mountain of nine columns, where the Ace is the highest card.",
        layout: "Nine columns hold one, two, three, four, five, four, three, two and one card, with only the last card of each open. The other 27 cards form the stock.",
        stock: "Turn one card at a time onto the waste. There is no redeal.",
        tip: "The Twos start the foundations, so dig for them first. An Ace is only worth playing to a gap, since it goes home last.",
        objective: "Build four suited foundations from Two up to King and then Ace.",
        moves: &[
            "Build columns down one rank at a time in alternating colours. A King goes on an Ace, but an Ace never goes on a Two.",
            "Move any ordered run from one column to another.",
            "Only an Ace, or a run it leads, can go to an empty column.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["aces high", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
