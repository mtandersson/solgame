use std::sync::Arc;

use super::interchange::interchange;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Redeals, StockPolicy, ZoneRole};
use crate::games::large::{empty_columns_take, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("triple-interchange", "Triple Interchange", None);

pub fn triple_interchange() -> Arc<GameSpec> {
    let mut spec = enlarge(interchange(), IDENTITY, 3, 9);
    spec.deal = (0..9)
        .map(|row| DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: row % 2 == 0,
        })
        .chain([REST])
        .collect();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Unlimited,
    });
    empty_columns_take(&mut spec, EmptyAccepts::Any);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_interchange, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Interchange with three decks: every second card in the columns is hidden.",
        layout: "Nine columns hold nine cards each. Every second card is face down; the first and the last are open. The other 75 cards form the stock.",
        stock: "Turn one card at a time onto the waste. The waste can be turned over any number of times.",
        tip: "One move is often enough to turn up the next hidden card, so spread the work over several columns.",
        objective: "Move all 156 cards home: twelve foundations from Ace to King, three in each suit.",
        moves: &[
            "Build columns downward in the same suit, moving any ordered part of a run.",
            "Any card or run can fill an empty column.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "alternating facing", "same suit", "unlimited redeals"],
    navigation: Navigation::Piles,
});
