use std::sync::Arc;

use super::builders::open_castle;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fortress", "Fortress", None);
pub const FORTRESS: &str = IDENTITY.key;

pub fn fortress() -> Arc<GameSpec> {
    open_castle(
        IDENTITY,
        &[6, 6, 5, 5, 5, 5, 5, 5, 5, 5],
        RankStep::Adjacent,
        SuitRule::Same,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fortress, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TenNumbered),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Build suited sequences in either direction across ten open columns.",
        layout: "The first two columns start with six cards each and the other eight start with five. Every card is face up.",
        stock: "The whole deck is already on the table.",
        tip: "Keep an empty column free when you can; a single card of any rank can go there.",
        objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
        moves: &[
            "Move only the exposed top card of a column.",
            "On an occupied column, play a card of the same suit exactly one rank higher or lower; Ace and King do not connect.",
            "Fill a vacant column with any exposed single card.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["castle", "open tableau", "suited neighbors", "no stock"],
    navigation: Navigation::Piles,
});
