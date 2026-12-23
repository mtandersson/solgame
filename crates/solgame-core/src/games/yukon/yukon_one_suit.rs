use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{Table, ANY_SUIT};
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yukon-one-suit", "Yukon One Suit", None);

pub fn yukon_one_suit() -> Arc<GameSpec> {
    Table {
        run_suits: Some(vec![Suit::Spades; 4]),
        onto: ANY_SUIT,
        ..Table::russian(
            1,
            [vec![(1, 1)], (6..=11).map(|height| (height, 5)).collect()].concat(),
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yukon_one_suit, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "A gentle Yukon played with spades only.",
        layout: "Four sets of spades. The first column holds one open card. The other six hold six to eleven cards, each with its last five open.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Four cards of each rank fit, so choose the move that turns up a hidden card.",
        objective: "Build four foundations of spades from Ace through King.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["one suit", "unordered groups", "no stock"],
    navigation: Navigation::Piles,
});
