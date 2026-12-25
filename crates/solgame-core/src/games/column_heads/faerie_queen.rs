use super::builders::{Heads, Homes};
use crate::games::klondike::table::ANY_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("faerie-queen", "Faerie Queen", None);

pub fn faerie_queen() -> Arc<GameSpec> {
    Heads {
        homes: vec![Homes::up(Rank::Ace, 12)],
        onto: ANY_SUIT,
        waits: true,
        ..Heads::of(Rank::King)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, faerie_queen, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Salic Law with the Queens in play and columns that you build on in the end.",
        layout: "One King starts the first of eight columns. The other 103 cards are the stock.",
        objective: "Build eight foundations up from Ace to Queen. Suits do not matter. The Kings stay in their columns.",
        stock: "Deal one card at a time onto the last column. A King starts the next column. There is no redeal.",
        moves: &[
            "At any time, even between two deals, the last card of every column can go to a foundation.",
            "Once the stock is empty, build the columns down, whatever the suits, one card at a time.",
            "Then a column with only its King takes any card.",
            "The Kings never move.",
        ],
        tip: "Clear a short column first. A lone King is the place for the cards in your way.",
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "any suit", "no redeal"],
    navigation: Navigation::Piles,
});
