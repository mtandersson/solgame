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
        tip: "Keep an empty column free when you can; a single card of any rank can go there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["castle", "open tableau", "suited neighbors", "no stock"],
    navigation: Navigation::Piles,
});
