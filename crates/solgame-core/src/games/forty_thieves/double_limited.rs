use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::large::{columns, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-limited", "Double Limited", None);

pub fn double_limited() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 4, 16);
    spec.deal = vec![columns(vec![3; 16], 3), REST];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_limited, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Limited doubled to four decks and sixteen short columns.",
        layout: "Sixteen columns of three open cards. The other 160 cards form the stock.",
        stock: "Turn one card at a time onto the waste. There is no redeal.",
        tip: "Empty several of the short columns early, and avoid leaving low cards in the waste.",
        objective: "Move all 208 cards home: sixteen foundations from Ace to King, four in each suit.",
        moves: &[
            "Build columns downward in the same suit, one card at a time.",
            "Any available card can fill an empty column.",
            "A run in suit can move together when there are enough empty columns to carry it card by card.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
