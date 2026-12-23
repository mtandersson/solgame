use std::sync::Arc;

use super::builders::golf_profile;
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, FocusPolicy, Navigation, RuleText, Strip,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::golf::CARDS_PER_COLUMN;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("golf-non-wrapping", "Golf", None);
pub const GOLF_NON_WRAPPING: &str = IDENTITY.key;

pub fn golf() -> Arc<GameSpec> {
    golf_profile(
        IDENTITY,
        DealStep::BatchEach {
            role: ZoneRole::Tableau,
            count: CARDS_PER_COLUMN as u8,
            face_up: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, golf, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        activation: Activation::PlayOnClick,
        focus: FocusPolicy::ColumnsAndStock,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Clear the columns by moving a card one rank from the waste.",
        layout: "Seven columns of five face-up cards sit above the stock and a waste pile that starts with one card.",
        tip: "Before playing a card, look for a chain of adjacent ranks that clears several columns.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["adjacent ranks", "single pass", "no wrapping"],
    navigation: Navigation::ExposedCards,
}).also_called(&["One Foundation"]);
