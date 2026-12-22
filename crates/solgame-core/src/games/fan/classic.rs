use std::sync::Arc;

use super::builders::{build_fan, FanHomes, FanOpening, FanRules};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fan", "Fan", None);
pub const FAN: &str = IDENTITY.key;

pub fn fan() -> Arc<GameSpec> {
    build_fan(
        IDENTITY,
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Same,
            empty: EmptyAccepts::Rank(Rank::King),
            capacity: None,
            opening_bottom: None,
            redeal: None,
            opening: FanOpening::FullDeck,
            homes: FanHomes::Suited,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fan, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Build four foundations from eighteen open fans, without redeals.",
        layout: "Seventeen fans start with three cards and the last starts with one.",
        stock: "There is no stock and the fans are never redealt.",
        tip: "A freed fan can hold a King and expose the card beneath it in its old fan.",
        objective: "Move all 52 cards onto four suited Ace-to-King foundations.",
        moves: &[
            "Only the top card of a fan can move.",
            "Inside a fan, build down by one rank in the same suit. Only a King can fill a vacancy.",
            "Build each foundation up in suit from Ace. Its cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["fans", "open tableau", "same suit", "no redeal"],
    navigation: Navigation::Piles,
});
