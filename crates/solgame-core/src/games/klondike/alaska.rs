use std::sync::Arc;

use super::russian::russian;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameId, GameSpec, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alaska", "Alaska", None);
pub const ALASKA: &str = IDENTITY.key;

/// Alaska uses the Yukon opening with bidirectional same-suit building.
pub fn alaska() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(russian());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto.rank = RankStep::Adjacent;
        }
    }
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alaska, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Build one rank higher or lower in the same suit.",
        layout: "The first column holds one open card. The next six hold one through six hidden cards, with five open cards on each.",
        tip: "Look in both directions for a move that uncovers a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "both directions", "no stock"],
    navigation: Navigation::Piles,
});
