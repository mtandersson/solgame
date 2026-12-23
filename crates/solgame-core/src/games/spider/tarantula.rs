use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{ColourRule, GameSpec, MaxRun, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tarantula", "Tarantula", None);
pub const TARANTULA: &str = IDENTITY.key;

pub fn tarantula() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, IDENTITY);
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::Unlimited;
    transfer.run.colour = ColourRule::Same;
    transfer.run.suit = SuitRule::Any;
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tarantula, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Carry descending runs in one colour even when both suits appear.",
        layout: "Two decks form four columns of six cards and six columns of five. Each initially shows just its top card.",
        tip: "A mixed red or black group moves easily, but sort it by suit before completing the run.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
