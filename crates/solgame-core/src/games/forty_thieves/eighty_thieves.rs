use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::large::{columns, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eighty-thieves", "Eighty Thieves", None);

pub fn eighty_thieves() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 4, 10);
    spec.deal = vec![columns(vec![8; 10], 8), REST];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eighty_thieves, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with four decks and columns twice as deep.",
        layout: "Ten columns of eight open cards. The other 128 cards form the stock.",
        stock: "Turn one card at a time onto the waste. There is no redeal.",
        tip: "Look for the column whose cards find new places soonest and work on that one alone.",
        objective: "Move all 208 cards home: sixteen foundations from Ace to King, four in each suit.",
        moves: &[
            "Build columns downward in the same suit, one card at a time.",
            "Any available card can fill an empty column.",
            "A run in suit can move together when there are enough empty columns to carry it card by card.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
