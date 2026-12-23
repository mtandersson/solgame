use std::sync::Arc;

use super::table::{finish, Table, Target};
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, WinRule, ZoneRole};
use crate::games::removal::builders::add_rows;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("escalator", "Escalator", None);

pub fn escalator() -> Arc<GameSpec> {
    use ZoneRole::Pyramid;
    let mut spec = Table {
        decks: 1,
        columns: 0,
        height: 0,
        target: Target::Waste,
        wraps: true,
    }
    .spec(IDENTITY);
    add_rows(&mut spec.zones, "pyramid", 7, (0, 1));
    spec.deal[0] = DealStep::OneEach {
        role: Pyramid,
        face_up: true,
    };
    for rule in &mut spec.rules {
        rule.from = Pyramid;
    }
    spec.win = WinRule::ZonesEmpty(Pyramid);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, escalator, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        activation: Activation::PlayOnClick,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Take a pyramid apart by the rules of Golf.",
        layout: "Twenty-eight open cards form a pyramid of seven rows. One card starts the waste and the other 23 are the stock.",
        stock: "Turn one card onto the waste whenever you like. There is no redeal.",
        tip: "Work on both ends of the bottom row. The middle opens by itself.",
        objective: "Clear the whole pyramid.",
        moves: &[
            "Play an uncovered card on the waste if it is one rank higher or lower, whatever the suit.",
            "King and Ace are neighbours.",
            "A card is uncovered when neither of the two cards on it is left.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["pyramid", "wrapping", "single pass"],
    navigation: Navigation::ExposedCards,
});
