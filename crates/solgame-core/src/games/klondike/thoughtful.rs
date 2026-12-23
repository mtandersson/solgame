use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameId, GameSpec, Redeals};
use crate::{DrawProfile, KlondikeLayout};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thoughtful", "Thoughtful", None);
pub const THOUGHTFUL: &str = IDENTITY.key;

/// Thoughtful keeps Klondike's layout and transfers, but opens every tableau
/// card. The default catalog ID is reserved for Draw Three with unlimited redeals.
pub fn thoughtful(draw: DrawProfile, redeals: Redeals) -> Arc<GameSpec> {
    let draw = draw.count() as u8;
    let id = match (draw, redeals) {
        (3, Redeals::Unlimited) => GameId::new(IDENTITY.key),
        (_, Redeals::Unlimited) => GameId::new(format!("thoughtful-draw{draw}")),
        (_, Redeals::OneFewerEachPass) => GameId::new(format!("thoughtful-draw{draw}-rush")),
        (_, Redeals::Limited(limit)) => {
            GameId::new(format!("thoughtful-draw{draw}-redeals{limit}"))
        }
    };
    build(
        id,
        IDENTITY.title,
        draw,
        redeals,
        KlondikeLayout::Thoughtful,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || thoughtful(DrawProfile::Three, Redeals::Unlimited), CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Plan ahead with every tableau card in view.",
        layout: "The seven columns hold one through seven face-up cards. The stock remains hidden.",
        tip: "Use the visible cards to choose which order to empty columns; you need not guess what is buried.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "draw three"],
    navigation: Navigation::Piles,
});
