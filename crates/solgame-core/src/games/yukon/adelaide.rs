use std::sync::Arc;

use super::builders::{checked, renamed};
use super::outback::outback;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals, StockPolicy};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("adelaide", "Adelaide", None);

pub fn adelaide() -> Arc<GameSpec> {
    let mut spec = renamed(outback(), IDENTITY);
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    adelaide,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Yukon,
        rules: RuleText {
            summary: "Outback with a second walk through the stock.",
            layout: "Eight columns of seven open cards. The other 48 cards are the stock.",
            tip: "Use the first pass to learn where the Kings and Aces lie.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "unordered groups", "one redeal"],
        navigation: Navigation::Piles,
    },
);
