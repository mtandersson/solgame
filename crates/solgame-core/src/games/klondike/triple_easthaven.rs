use std::sync::Arc;

use super::builders::allow_takeback;
use super::easthaven::easthaven;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};
use crate::games::large::{columns, empty_columns_take, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("triple-easthaven", "Triple Easthaven", None);

pub fn triple_easthaven() -> Arc<GameSpec> {
    let mut spec = enlarge(easthaven(), IDENTITY, 3, 12);
    spec.deal = vec![columns(vec![3; 12], 1), REST];
    empty_columns_take(&mut spec, EmptyAccepts::Any);
    allow_takeback(&mut spec);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_easthaven, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Three decks arrive in rows that cover the runs you are building.",
        layout: "Twelve columns hold three cards each with only the last one open. The other 120 cards form the stock.",
        stock: "The stock deals one open card onto every column, empty ones included. There are ten rows and no redeal.",
        tip: "Do as much as you can before each new row, and send exposed Aces and Twos home first.",
        objective: "Move all 156 cards home: twelve foundations from Ace to King, three in each suit.",
        moves: &[
            "Build columns downward in alternating colors, moving any ordered part of a run.",
            "Any card or run can fill an empty column.",
            "Start a foundation with any Ace and build it up in that suit.",
            "You can bring the top card of a foundation back if it fits a column.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "stock rows", "alternating colors", "single pass"],
    navigation: Navigation::Piles,
});
