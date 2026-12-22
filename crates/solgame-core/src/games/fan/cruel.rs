use std::sync::Arc;

use super::builders::{build_fan, FanHomes, FanOpening, FanRules};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cruel", "Cruel", None);
pub const CRUEL: &str = IDENTITY.key;

pub fn cruel() -> Arc<GameSpec> {
    build_fan(
        IDENTITY,
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Same,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: Some(DealStep::OrderedFans { batch: 4 }),
            opening: FanOpening::AcesHome,
            homes: FanHomes::Suited,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cruel, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(6)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Build down in suit, and redeal the twelve fans without changing the order of the cards.",
        layout: "The Aces start at home, and the other cards form twelve open fans of four.",
        stock: "Redeal (D) whenever it would change the fans. There is no shuffle, draw pile or limit on redeals.",
        tip: "Removing a top card changes how the next redeal breaks the remaining cards into groups of four.",
        objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
        moves: &[
            "Move one top card onto a card exactly one rank higher of the same suit.",
            "Empty fans cannot be filled by a move.",
            "A redeal reads each fan from the top, working left to right, then repartitions that sequence into fans of four.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "open tableau", "aces home", "ordered redeal"],
    navigation: Navigation::Piles,
});
