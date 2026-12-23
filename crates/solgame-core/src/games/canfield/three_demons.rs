use std::sync::Arc;

use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, ZoneRole};
use crate::games::large::{empty_columns_take, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("three-demons", "Three Demons", None);

pub fn three_demons() -> Arc<GameSpec> {
    let mut spec = enlarge(canfield(), IDENTITY, 3, 9);
    let mut first_home = vec![0; 12];
    first_home[0] = 1;
    spec.deal = vec![
        DealStep::Heights {
            role: ZoneRole::Reserve,
            heights: vec![48],
            face_up_tail: 1,
        },
        DealStep::Heights {
            role: ZoneRole::Foundation,
            heights: first_home,
            face_up_tail: 1,
        },
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        REST,
    ];
    empty_columns_take(&mut spec, EmptyAccepts::BelowFoundationBase);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_demons, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Canfield with three decks, 9 columns and a reserve of 48 cards.",
        layout: "48 cards form the reserve with only the top one open. One card starts the first foundation, and nine columns start with one card each. The other 98 cards form the stock.",
        stock: "Turn three cards at a time onto the waste. The waste can be turned over any number of times.",
        tip: "Work through the reserve first: it is almost a third of the cards, and only its top card is open.",
        objective: "Move all 156 cards to the twelve foundations.",
        moves: &[
            "The rank of the first foundation card starts all the others. Build them up in suit, going on from King to Ace.",
            "Build columns downward in alternating colors, going on from Ace to King, and move any ordered part of a run.",
            "The top card of the reserve or the waste can go to a column or home.",
            "The reserve fills an empty column at once. When it runs out, an empty column takes only a card one rank below the first cards of the foundations, or a run it leads.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "reserve", "wrapping", "draw three"],
    navigation: Navigation::Piles,
});
