use std::sync::Arc;

use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::large::{enlarge, finish, REST};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("quadruple-canfield", "Quadruple Canfield", None);

pub fn quadruple_canfield() -> Arc<GameSpec> {
    let mut spec = enlarge(canfield(), IDENTITY, 4, 8);
    let mut first_home = vec![0; 16];
    first_home[0] = 1;
    spec.deal = vec![
        DealStep::Heights {
            role: ZoneRole::Reserve,
            heights: vec![39],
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
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadruple_canfield, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Canfield with four decks, 8 columns and a reserve of 39 cards.",
        layout: "39 cards form the reserve with only the top one open. One card starts the first foundation, and eight columns start with one card each. The other 160 cards form the stock.",
        stock: "Turn three cards at a time onto the waste. The waste can be turned over any number of times.",
        tip: "Play from the reserve whenever you can; it feeds every column you empty.",
        objective: "Move all 208 cards to the sixteen foundations.",
        moves: &[
            "The rank of the first foundation card starts all the others. Build them up in suit, going on from King to Ace.",
            "Build columns downward in alternating colors, going on from Ace to King, and move any ordered part of a run.",
            "The top card of the reserve or the waste can go to a column or home.",
            "The reserve fills an empty column at once. When it runs out, any card can go there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["four decks", "reserve", "wrapping", "draw three"],
    navigation: Navigation::Piles,
});
