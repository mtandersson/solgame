use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::large::{columns, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sixty-thieves", "Sixty Thieves", None);

pub fn sixty_thieves() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 3, 12);
    spec.deal = vec![columns(vec![5; 12], 5), REST];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sixty_thieves, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with a third deck and two more columns.",
        layout: "Twelve columns of five open cards. The other 96 cards form the stock.",
        stock: "Turn one card at a time onto the waste. There is no redeal.",
        tip: "An empty column is worth more than a tidy one. Clear one before the waste grows deep.",
        objective: "Move all 156 cards home: twelve foundations from Ace to King, three in each suit.",
        moves: &[
            "Build columns downward in the same suit, one card at a time.",
            "Any available card can fill an empty column.",
            "A run in suit can move together when there are enough empty columns to carry it card by card.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
