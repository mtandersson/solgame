use std::sync::Arc;

use super::builders::{add_pyramid, finish, pairing, Supply};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{GameSpec, PairMatch, Redeals, WinRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("king-tut", "King Tut", None);

pub fn king_tut() -> Arc<GameSpec> {
    let supply = Supply::Waste {
        draw: 3,
        redeals: Redeals::Unlimited,
        open: false,
    };
    let mut spec = pairing(IDENTITY, 1, PairMatch::Sum(13), supply, add_pyramid);
    spec.win = WinRule::ZonesEmpty(ZoneRole::Pyramid);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, king_tut, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pyramid with three cards at a time and as many redeals as you like.",
        layout: "Twenty-eight cards form a pyramid of seven rows. The other 24 cards are the stock.",
        stock: "Turn up to three cards at a time onto the waste. Only its top card can be paired. The waste can be turned over as often as you like.",
        tip: "Every card you take from the waste shifts the next round. Use that to reach buried ones.",
        objective: "Clear the whole pyramid.",
        moves: &[
            "Remove two uncovered cards whose ranks add up to 13. Jack is 11 and Queen is 12.",
            "Remove an uncovered King by itself.",
            "The top of the waste can be paired too.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 13", "draw three", "unlimited redeals"],
    navigation: Navigation::ExposedCards,
});
