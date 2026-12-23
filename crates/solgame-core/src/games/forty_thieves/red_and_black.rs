use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, Redeals, ZoneRole};
use crate::games::klondike::table::{equal, validated, Feed, Table, ALTERNATING};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("red-and-black", "Red and Black", None);

pub fn red_and_black() -> Arc<GameSpec> {
    let table = Table {
        opening: [
            vec![DealStep::RanksToPiles {
                role: ZoneRole::Foundation,
                ranks: vec![Rank::Ace; 8],
            }],
            equal(8, 1, 1),
        ]
        .concat(),
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    for rule in spec
        .rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Foundation)
    {
        rule.onto = Link {
            rank: RankStep::Ascending,
            ..ALTERNATING
        };
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, red_and_black, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Everything alternates between red and black, even the foundations.",
        layout: "The eight Aces start the foundations. Eight columns hold one open card each, and the other 88 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Two different cards fit on every foundation. Send the one that frees more.",
        objective: "Build eight foundations from Ace through King in alternating colours.",
        moves: &[
            "Build columns down in alternating colours.",
            "Move an ordered run of alternating colours as one.",
            "An empty column takes any single card or movable run.",
            "Play top cards and the top of the waste to the foundations, red on black and black on red. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating homes", "single pass"],
    navigation: Navigation::Piles,
});
