use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, RankStep, Redeals, ZoneRole};
use crate::games::klondike::table::{equal, homes_first, validated, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eights-down", "Eights Down", None);

pub fn eights_down() -> Arc<GameSpec> {
    let upward = Link {
        rank: RankStep::Ascending,
        ..SAME_SUIT
    };
    let table = Table {
        opening: homes_first(Rank::Eight, 2, equal(6, 1, 1)),
        base: Rank::Eight,
        onto: upward,
        run: upward,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Foundation)
    {
        rule.onto.rank = RankStep::DescendingWrap;
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eights_down, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Everything runs the other way: foundations down and columns up.",
        layout: "The eight Eights start the foundations. Six columns hold one open card each, and the other 90 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. The waste can be turned over once.",
        tip: "Low cards make the best bases here, because columns are built up.",
        objective: "Build eight suited foundations down from Eight to Nine, two in each suit. The King follows the Ace.",
        moves: &[
            "Build columns up one rank at a time in the same suit.",
            "Move an ordered run of one suit as one.",
            "An empty column takes any single card or movable run.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "eights dealt", "building up"],
    navigation: Navigation::Piles,
});
