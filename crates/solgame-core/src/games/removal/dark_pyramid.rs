use std::sync::Arc;

use super::builders::{add_pyramid, finish, pairing, Supply};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{DealStep, GameSpec, PairMatch, Redeals, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dark-pyramid", "Dark Pyramid", None);

pub fn dark_pyramid() -> Arc<GameSpec> {
    let supply = Supply::Waste {
        draw: 1,
        redeals: Redeals::Limited(2),
        open: true,
    };
    let mut spec = pairing(IDENTITY, 1, PairMatch::Sum(13), supply, add_pyramid);
    let columns = (0..28).map(|card| (1, u8::from(card >= 21))).collect();
    spec.deal[0] = DealStep::OpenTails {
        role: ZoneRole::Pyramid,
        columns,
    };
    spec.flip_exposed = true;
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dark_pyramid, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pyramid where only the bottom row is open.",
        layout: "Twenty-eight cards form a pyramid of seven rows. Only the bottom row is open. The other 24 cards are the stock.",
        tip: "You cannot see what comes next, so take the pairs that uncover the most cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["hidden cards", "sum 13", "two redeals"],
    navigation: Navigation::ExposedCards,
});
