use std::sync::Arc;

use super::builders::{build_fan, FanHomes, FanOpening, FanRules};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scotch-patience", "Scotch Patience", None);
pub const SCOTCH_PATIENCE: &str = IDENTITY.key;

pub fn scotch_patience() -> Arc<GameSpec> {
    build_fan(
        IDENTITY,
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Any,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: None,
            opening: FanOpening::FullDeck,
            homes: FanHomes::Alternating,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scotch_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Build down by rank in the fans and switch colours as you build up at home.",
        layout: "Seventeen fans have three face-up cards and the last fan has one; all four foundations start empty.",
        tip: "Look one card deeper in a fan before taking a card home so you keep useful ranks in play.",
        objective: "Build four foundations up from Ace to King in alternating colours.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "alternating homes", "single card"],
    navigation: Navigation::Piles,
});
