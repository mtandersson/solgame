use std::sync::Arc;

use super::cell_builders::finish;
use super::table::{Table, OTHER_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, ZoneRole};
use crate::Suit;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("chinese-freecell", "Chinese FreeCell", None);
pub const CHINESE_FREECELL: &str = IDENTITY.key;

pub fn chinese_freecell() -> Arc<GameSpec> {
    let mut spec = Table {
        homes: 6,
        build: OTHER_SUIT,
        ..Table::new(2, 11, 4)
    }
    .kings_only()
    .spec(IDENTITY);
    // Two decks without their clubs.
    let suits = [Suit::Spades, Suit::Hearts, Suit::Diamonds].repeat(2);
    let homes = spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Foundation);
    for (home, &suit) in homes.zip(&suits) {
        home.fixed_suit = Some(suit);
        home.capacity = Some(13);
    }
    spec.run_suits = Some(suits);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chinese_freecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks without clubs, built down on any other suit.",
        layout: "The spades, hearts and diamonds of two decks lie open in eleven columns: eight cards in the first and seven in each of the others. The four cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Four of the six next cards fit on any card. Choose the one that opens a King.",
        objective: "Build six suited foundations from Ace through King, two in each of the three suits.",
        moves: &[
            "Build down one rank at a time on a card of another suit.",
            "Only a King, or a run it leads, starts an empty column. A run may hold one card more than there are empty cells.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["three suits", "kings only", "78 cards"],
    navigation: Navigation::Piles,
});
