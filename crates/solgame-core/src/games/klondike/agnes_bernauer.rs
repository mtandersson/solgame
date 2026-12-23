use std::sync::Arc;

use super::builders::validated;
use super::table::{open_staircase, Feed, Table, ALTERNATING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("agnes-bernauer", "Agnes Bernauer", None);

pub fn agnes_bernauer() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ALTERNATING
    };
    let first_home = DealStep::FirstCardToSuitPile {
        role: ZoneRole::Foundation,
    };
    let mut spec = Table {
        opening: [vec![first_home], open_staircase()].concat(),
        onto: down,
        run: down,
        empty: EmptyAccepts::BelowFoundationBase,
        ..Table::new(1, 7, Feed::Reserves(7))
    }
    .spec(IDENTITY);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = EmptyAccepts::InitialFoundationBase;
        }
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, agnes_bernauer, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike with open columns, where the stock feeds seven reserves.",
        layout: "One card starts its foundation and sets the starting rank for all four. Seven columns hold one to seven open cards, seven reserves hold one open card each, and the other 16 cards are the stock.",
        stock: "Deal one open card onto every reserve: two full rows and a last row of two. No redeal.",
        tip: "Every new row buries the reserves. Play what you can from them before you deal.",
        objective: "Build four suited foundations up from the dealt rank, going from King to Ace, until each holds 13 cards.",
        moves: &[
            "Build columns down one rank at a time in alternating colours. A King goes on an Ace.",
            "Move any ordered run from one column to another.",
            "The top card of each reserve can go to a column or a foundation. Nothing can be put back on a reserve.",
            "An empty column takes only a card one rank below the first cards of the foundations, or a run it leads.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["dealt base rank", "open", "reserves", "stock rows"],
    navigation: Navigation::Piles,
});
