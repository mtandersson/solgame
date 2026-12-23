use std::sync::Arc;

use super::builders::{finish, open_castle, with_suited_homes};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, DealStep, GameSpec, RankStep, SuitRule, ZoneRole};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("castles-in-spain", "Castles in Spain", None);
pub const CASTLES_IN_SPAIN: &str = IDENTITY.key;

pub fn castles_in_spain() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        IDENTITY,
        &[4; 13],
        RankStep::Descending,
        SuitRule::Any,
    ));
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![4; 13],
        face_up_tail: 1,
    };
    spec.rules[0].onto.colour = ColourRule::Alternating;
    spec.flip_exposed = true;
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, castles_in_spain, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::ThirteenHomes),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Uncover thirteen short columns while building in alternating colours.",
        layout: "Each column starts with three hidden cards and one open card. The four suited foundations are empty.",
        tip: "Use an empty column to expose another covered card, even when the card you can move is not a King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "hidden tableau", "single card"],
    navigation: Navigation::Piles,
});
