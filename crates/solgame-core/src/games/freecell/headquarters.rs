use std::sync::Arc;

use super::cell_builders::{cell, common, finish, homes, routes, UP_SUITED};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("headquarters", "Headquarters", None);
pub const HEADQUARTERS: &str = IDENTITY.key;

pub fn headquarters() -> Arc<GameSpec> {
    let mut spec = common(IDENTITY, 2, 8);
    spec.zones.extend((0..6).map(|i| cell(i, true)));
    spec.zones.extend(homes(8, true, 13, 0));
    spec.deal = vec![DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![13; 8],
        face_up_tail: 13,
    }];
    spec.rules = routes(
        EmptyAccepts::None,
        true,
        UP_SUITED,
        EmptyAccepts::Rank(Rank::Ace),
    );
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, headquarters, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::LayeredCells),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Park whole alternating runs in six holding fans.",
        layout: "Two decks start open in eight columns of thirteen. Six holding fans and eight foundations are empty.",
        stock: "There is no stock or redeal.",
        tip: "Keep a spare holding fan: an empty tableau column cannot be refilled by a move.",
        objective: "Build all 104 cards home in eight suited Ace-to-King piles.",
        moves: &[
            "Move descending, alternating-colour tails between occupied tableau columns.",
            "An empty holding fan accepts an entire valid tail. An occupied one cannot receive cards.",
            "Pick a card depth in a holding fan to move that card and all cards above it. Only the top card can go home.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "multi-card cells", "closed gaps"],
    navigation: Navigation::Piles,
});
